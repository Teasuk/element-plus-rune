//! Interactive Element Plus `2.14.10` `Card` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/card/{basic,simple,with-images,shadow}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::data::{Card, CardShadow};
use element_plus_rune::prelude::*;
use element_plus_rune::types::{ComponentSize, hex, rgba};
use rune::{El, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const STORE_KEY_FLUSH_IMAGE: &str = "card-demo-with-images-flush";

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "将信息聚合在卡片容器中展示，对齐 Element Plus 2.14.10 的 header/body/footer 插槽、body 样式覆写、暗色覆盖表面与 box-shadow-light 阴影模式。"
    } else {
        "Integrate information in a card container matching Element Plus 2.14.10 header/body/footer slots, body layout customization, dark overlay surface, and box-shadow-light shadow modes."
    };

    col()
        .key("ep-doc-card")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "card-demo-basic",
            if is_zh {
                "基础用法 (basic)"
            } else {
                "Basic usage"
            },
            if is_zh {
                "卡片包含 header、body 和 footer，其中 header 与 footer 均可选。"
            } else {
                "Card is made up of header, body, and footer. Header and footer are optional."
            },
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "card-demo-simple",
            if is_zh {
                "简单卡片 (simple)"
            } else {
                "Simple card"
            },
            if is_zh {
                "可以省略 header 与 footer，仅展示内容区域。"
            } else {
                "The header and footer parts can be omitted."
            },
            build_simple(cx),
            cx,
        ))
        .child(demo_card(
            "card-demo-with-images",
            if is_zh {
                "有图片内容 (with-images)"
            } else {
                "With images"
            },
            if is_zh {
                "离线矢量插画零网络请求渲染，并可切换默认内边距与无边距（body_no_padding）模式。"
            } else {
                "Displays a crisp offline vector hamburger illustration with zero network fetches; toggle between default body padding and flush layout."
            },
            build_with_images(cx),
            cx,
        ))
        .child(demo_card(
            "card-demo-shadow",
            if is_zh {
                "卡片阴影 (shadow)"
            } else {
                "Shadow"
            },
            if is_zh {
                "通过 shadow 属性设置阴影显示时机：always、hover（支持悬停与键盘聚焦）或 never。"
            } else {
                "The shadow attribute determines when card shadows are displayed: always, hover (pointer hover or keyboard focus), or never."
            },
            build_shadow(cx),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "Card 属性与插槽"
            } else {
                "Card Attributes & Slots"
            },
            CARD_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "simple" => build_simple(cx),
        "with-images" => build_with_images(cx),
        "shadow" => build_shadow(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());

    let header_el = row()
        .w_full()
        .justify_between()
        .center_y()
        .child(
            text(if is_zh { "卡片名称" } else { "Card name" })
                .font(theme.font_base())
                .color(theme.text_color_primary),
        );

    let items = (1..=4).map(|o| {
        text(if is_zh {
            format!("列表内容 {o}")
        } else {
            format!("List item {o}")
        })
        .font(theme.font_base())
        .color(theme.text_color_regular)
    });

    col().w_full().min_w(0.0).child(
        Card::new()
            .key("card-basic-sample")
            .w_full()
            .max_w(480.0)
            .header(header_el)
            .body_gap(18.0)
            .children(items)
            .footer(if is_zh {
                "页脚内容"
            } else {
                "Footer content"
            })
            .build(cx),
    )
}

fn build_simple(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());

    let items = (1..=4).map(|o| {
        text(if is_zh {
            format!("列表内容 {o}")
        } else {
            format!("List item {o}")
        })
        .font(theme.font_base())
        .color(theme.text_color_regular)
    });

    col().w_full().min_w(0.0).child(
        Card::new()
            .key("card-simple-sample")
            .w_full()
            .max_w(480.0)
            .body_gap(18.0)
            .children(items)
            .build(cx),
    )
}

fn build_with_images(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let flush = cx
        .store()
        .get::<bool>(cx.scope(), STORE_KEY_FLUSH_IMAGE)
        .unwrap_or(false);

    let st = cx.store().clone();
    let sc = cx.scope().to_owned();
    let toggle_btn = Button::new(if flush {
        if is_zh {
            "恢复默认内边距"
        } else {
            "Use default padding"
        }
    } else if is_zh {
        "切换无边距图片"
    } else {
        "Use flush image (body_no_padding)"
    })
    .key("card-img-pad-toggle")
    .size(ComponentSize::Small)
    .primary()
    .plain(!flush)
    .on_press_any(move |_| {
        st.set(&sc, STORE_KEY_FLUSH_IMAGE, !flush);
    })
    .build(cx);

    let mut card = Card::new()
        .key("card-image-sample")
        .w_full()
        .max_w(480.0)
        .header(if is_zh {
            "美味汉堡"
        } else {
            "Yummy hamburger"
        })
        .child(hamburger_illustration(theme.dark));
    if flush {
        card = card.body_no_padding();
    }

    col()
        .w_full()
        .min_w(0.0)
        .gap(12.0)
        .child(row().flex_wrap().gap(8.0).center_y().child(toggle_btn))
        .child(card.build(cx))
}

/// Pure vector hamburger illustration rendered offline with Rune primitives (zero network fetches).
fn hamburger_illustration(dark: bool) -> El {
    let backdrop = if dark { hex(0x2B241E) } else { hex(0xFFF3E4) };
    let plate_shadow = if dark {
        rgba(0, 0, 0, 0.42)
    } else {
        rgba(120, 72, 24, 0.16)
    };
    let bun_top = hex(0xE89B42);
    let bun_top_hi = hex(0xF6C070);
    let bun_bottom = hex(0xD98B36);
    let sesame = hex(0xFFF4D6);
    let lettuce = hex(0x63B847);
    let lettuce_hi = hex(0x82D160);
    let tomato = hex(0xE04F3E);
    let cheese = hex(0xF5BE2E);
    let patty = hex(0x6E3B25);
    let patty_char = hex(0x522918);

    let seeds: [(f32, f32); 7] = [
        (48.0, 20.0),
        (82.0, 12.0),
        (118.0, 18.0),
        (150.0, 24.0),
        (68.0, 30.0),
        (104.0, 32.0),
        (136.0, 34.0),
    ];

    let mut top_bun = el()
        .w(200.0)
        .h(56.0)
        .corners([100.0, 100.0, 16.0, 16.0])
        .fill(bun_top)
        .child(
            el().pin(Some(24.0), Some(10.0), Some(48.0), None)
                .h(18.0)
                .radius(9.0)
                .fill(bun_top_hi.alpha(0.55)),
        );
    for (i, (sx, sy)) in seeds.into_iter().enumerate() {
        top_bun = top_bun.child(
            el().key(format!("burger-seed-{i}"))
                .pin(Some(sx), Some(sy), None, None)
                .size(10.0, 5.0)
                .radius(3.0)
                .fill(sesame),
        );
    }

    let lettuce_layer = row()
        .w(214.0)
        .h(16.0)
        .justify_between()
        .center_y()
        .child(el().w(44.0).h(14.0).radius(7.0).fill(lettuce))
        .child(el().w(48.0).h(16.0).radius(8.0).fill(lettuce_hi))
        .child(el().w(46.0).h(14.0).radius(7.0).fill(lettuce))
        .child(el().w(48.0).h(16.0).radius(8.0).fill(lettuce_hi))
        .child(el().w(40.0).h(14.0).radius(7.0).fill(lettuce));

    let tomato_layer = row()
        .w(198.0)
        .h(14.0)
        .justify_between()
        .child(el().w(94.0).h(14.0).radius(7.0).fill(tomato))
        .child(el().w(94.0).h(14.0).radius(7.0).fill(tomato));

    let cheese_layer = el()
        .w(208.0)
        .h(12.0)
        .radius(4.0)
        .fill(cheese)
        .child(
            el().pin(Some(42.0), Some(8.0), None, None)
                .w(26.0)
                .h(14.0)
                .corners([0.0, 0.0, 8.0, 8.0])
                .fill(cheese),
        )
        .child(
            el().pin(Some(140.0), Some(8.0), None, None)
                .w(22.0)
                .h(12.0)
                .corners([0.0, 0.0, 7.0, 7.0])
                .fill(cheese),
        );

    let patty_layer = el()
        .w(206.0)
        .h(26.0)
        .radius(13.0)
        .fill(patty)
        .child(
            el().pin(Some(24.0), Some(6.0), Some(24.0), None)
                .h(4.0)
                .radius(2.0)
                .fill(patty_char),
        )
        .child(
            el().pin(Some(36.0), Some(15.0), Some(36.0), None)
                .h(4.0)
                .radius(2.0)
                .fill(patty_char),
        );

    let bottom_bun = el()
        .w(200.0)
        .h(26.0)
        .corners([8.0, 8.0, 20.0, 20.0])
        .fill(bun_bottom);

    let plate_shadow_el = el().w(220.0).h(14.0).radius(7.0).fill(plate_shadow);

    el().key("card-hamburger-art")
        .w_full()
        .h(228.0)
        .fill(backdrop)
        .center()
        .child(
            col()
                .w_fit()
                .items_center()
                .gap(2.0)
                .child(top_bun)
                .child(lettuce_layer)
                .child(tomato_layer)
                .child(cheese_layer)
                .child(patty_layer)
                .child(bottom_bun)
                .child(plate_shadow_el),
        )
}

fn build_shadow(cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());

    row()
        .w_full()
        .min_w(0.0)
        .flex_wrap()
        .gap(16.0)
        .child(
            Card::new()
                .key("card-shadow-always")
                .grow(1.0)
                .min_w(220.0)
                .max_w(480.0)
                .shadow(CardShadow::Always)
                .body(if is_zh { "总是显示" } else { "Always" })
                .build(cx),
        )
        .child(
            Card::new()
                .key("card-shadow-hover")
                .grow(1.0)
                .min_w(220.0)
                .max_w(480.0)
                .shadow(CardShadow::Hover)
                .focusable(true)
                .body(if is_zh { "悬停 / 聚焦显示" } else { "Hover" })
                .build(cx),
        )
        .child(
            Card::new()
                .key("card-shadow-never")
                .grow(1.0)
                .min_w(220.0)
                .max_w(480.0)
                .shadow(CardShadow::Never)
                .body(if is_zh { "从不显示" } else { "Never" })
                .build(cx),
        )
}

const CARD_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "header",
        desc: "Title or custom slot rendered in the top header band; empty text omits the band",
        ty: "impl Into<Slot>",
        default: "None",
    },
    ApiRow {
        name: "footer",
        desc: "Content or custom slot rendered in the bottom footer band; empty text omits the band",
        ty: "impl Into<Slot>",
        default: "None",
    },
    ApiRow {
        name: "body / child",
        desc: "Default card body slot or appended child elements inside the flex-growing body",
        ty: "impl Into<Slot> / El",
        default: "None",
    },
    ApiRow {
        name: "shadow",
        desc: "When to display box_shadow_light (always, hover/focus, or never)",
        ty: "CardShadow",
        default: "Always",
    },
    ApiRow {
        name: "body_padding",
        desc: "Override body padding (also body_padding_xy, body_padding_edges, body_no_padding)",
        ty: "f32",
        default: "card_padding (20px)",
    },
    ApiRow {
        name: "body_bg",
        desc: "Override background fill of the card body region",
        ty: "Color",
        default: "None",
    },
    ApiRow {
        name: "body_gap",
        desc: "Vertical spacing between multiple body child elements",
        ty: "f32",
        default: "0.0",
    },
    ApiRow {
        name: "focusable",
        desc: "Allow keyboard focus (.keyboard_focus_only()) to trigger Hover shadow",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "modify_header",
        desc: "Part modifier for the header band (header-class equivalent)",
        ty: "Fn(El, &ElTheme) -> El",
        default: "None",
    },
    ApiRow {
        name: "modify_body",
        desc: "Part modifier for the body region (body-class equivalent)",
        ty: "Fn(El, &ElTheme) -> El",
        default: "None",
    },
    ApiRow {
        name: "modify_footer",
        desc: "Part modifier for the footer band (footer-class equivalent)",
        ty: "Fn(El, &ElTheme) -> El",
        default: "None",
    },
];
