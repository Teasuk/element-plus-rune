//! Interactive Element Plus `2.14.10` `Text` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/text/{basic,sizes,truncated,override,mixed}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::basic::text::{Text, TextTag, TextType};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{Cursor, El, TxHandler, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const ALL_TYPES: [(TextType, &str); 6] = [
    (TextType::Default, "Default"),
    (TextType::Primary, "Primary"),
    (TextType::Success, "Success"),
    (TextType::Info, "Info"),
    (TextType::Warning, "Warning"),
    (TextType::Danger, "Danger"),
];

const TRUNC_WIDE_KEY: &str = "ep-doc-text/trunc-wide";
const LINE_CLAMP_KEY: &str = "ep-doc-text/line-clamp";
const MIXED_RATING_KEY: &str = "ep-doc-text/mixed-rating";

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "文本的常见操作与排版语义，完整对齐 Element Plus 2.14.10 的语义色、尺寸、单行省略、多行截断、标签覆写与混排。"
    } else {
        "Used for semantic text styling matching Element Plus 2.14.10 types, sizes, single-line truncation with overflow tooltip, multi-line clamp, tag overrides, and mixed content."
    };

    col()
        .key("ep-doc-text")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "text-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Use `text_type` (or shorthands `.primary()`, `.success()`, `.info()`, `.warning()`, `.danger()`) to define semantic text colors.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "text-demo-sizes",
            if is_zh { "尺寸 (sizes)" } else { "Sizes" },
            "Official Element Plus `$text-font-size` scale: Large (16px), Default (14px), and Small (12px) in Standard density.",
            build_sizes(cx),
            cx,
        ))
        .child(demo_card(
            "text-demo-truncated",
            if is_zh { "单行省略 (truncated)" } else { "Ellipsis (truncated)" },
            "Single-line truncation for fixed-width and parent-squeezed text. Auto overflow tooltip appears only when truncated unless overridden via `.tooltip(...)`.",
            build_truncated(cx),
            cx,
        ))
        .child(demo_card(
            "text-demo-line-clamp",
            if is_zh { "多行截断 (line-clamp)" } else { "Multi-line clamp (line-clamp)" },
            "Clamp wrapped text to a maximum number of lines with ellipsis. Pass `0` to disable clamping.",
            build_line_clamp(cx),
            cx,
        ))
        .child(demo_card(
            "text-demo-override",
            if is_zh { "覆盖元素 (override)" } else { "Override tag" },
            "Use `TextTag` variants (or shorthand methods) to render semantic styles such as bold, italic, subscript, superscript, inserted, deleted, marked, and inline code.",
            build_override(cx),
            cx,
        ))
        .child(demo_card(
            "text-demo-mixed",
            if is_zh { "混合使用 (mixed)" } else { "Mixed content" },
            "Compose `Text` inline with official icons, interactive controls, and `Button` components.",
            build_mixed(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Text 属性" } else { "Text Attributes" },
            TEXT_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "TextTag 语义标签" } else { "TextTag Variants" },
            TEXT_TAG_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "sizes" => build_sizes(cx),
        "truncated" => build_truncated(cx),
        "line-clamp" => build_line_clamp(cx),
        "override" => build_override(cx),
        "mixed" => build_mixed(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    row()
        .w_full()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .children(ALL_TYPES.into_iter().map(|(ty, lbl)| {
            Text::new(lbl)
                .key(format!("text-basic-{lbl}"))
                .text_type(ty)
                .selectable(true)
                .build(cx)
        }))
}

fn build_sizes(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let sizes = [
        (ComponentSize::Large, "Large", theme.font_size_medium),
        (ComponentSize::Default, "Default", theme.font_size_base),
        (ComponentSize::Small, "Small", theme.font_size_extra_small),
    ];

    col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .children(sizes.into_iter().map(|(sz, lbl, _px)| {
                    Text::new(lbl)
                        .key(format!("text-size-{lbl}"))
                        .size(sz)
                        .selectable(true)
                        .build(cx)
                })),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .children(sizes.into_iter().map(|(_sz, lbl, px)| {
                    pill_badge(
                        &format!("{lbl}: {px:.0}px"),
                        theme.fill_color_light,
                        theme.text_color_secondary,
                        Some(theme.border_color_lighter),
                        cx,
                    )
                })),
        )
}

fn build_truncated(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let scope = cx.scope().to_owned();
    let store = cx.store().clone();
    let is_wide = store.get::<bool>(&scope, TRUNC_WIDE_KEY).unwrap_or(false);
    let target_w = if is_wide { 360.0 } else { 150.0 };

    let toggle_scope = scope.clone();
    let toggle_store = store.clone();

    col()
        .w_full()
        .min_w(0.0)
        .gap(12.0)
        .child(
            Text::new("Self element set width 150px")
                .key("text-trunc-self")
                .w(150.0)
                .truncated(true)
                .build(cx),
        )
        .child(
            row()
                .w(150.0)
                .min_w(0.0)
                .child(
                    Text::new("Squeezed by parent element")
                        .key("text-trunc-parent")
                        .truncated(true)
                        .build(cx),
                ),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    Button::new(if is_wide {
                        "Set width: 150px (truncate)"
                    } else {
                        "Set width: 360px (fit)"
                    })
                    .key("text-trunc-toggle-width")
                    .size(ComponentSize::Small)
                    .primary()
                    .plain(true)
                    .on_press_any(move |_tx| {
                        toggle_store.set(&toggle_scope, TRUNC_WIDE_KEY, !is_wide);
                    })
                    .build(cx),
                )
                .child(
                    text(format!("Hover width: {target_w:.0}px"))
                        .font(theme.font_tabular(theme.font_size_extra_small))
                        .color(theme.text_color_secondary),
                ),
        )
        .child(
            row()
                .w_full()
                .min_w(0.0)
                .child(
                    Text::new("Show tooltip only when the text is truncated")
                        .key("text-trunc-auto-tip")
                        .w(target_w)
                        .truncated(true)
                        .build(cx),
                ),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .child(
                    Text::new("Tooltip suppressed via empty string")
                        .key("text-trunc-no-tip")
                        .w(150.0)
                        .truncated(true)
                        .tooltip("")
                        .build(cx),
                )
                .child(
                    Text::new("Custom tooltip override text here")
                        .key("text-trunc-custom-tip")
                        .w(150.0)
                        .truncated(true)
                        .tooltip("Custom overflow tooltip")
                        .build(cx),
                ),
        )
}

fn build_line_clamp(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let scope = cx.scope().to_owned();
    let store = cx.store().clone();
    let clamp_lines = store.get::<u32>(&scope, LINE_CLAMP_KEY).unwrap_or(2);
    let options: [(u32, &str); 4] = [(1, "1 line"), (2, "2 lines"), (3, "3 lines"), (0, "Off (0)")];

    col()
        .w_full()
        .min_w(0.0)
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .children(options.into_iter().map(|(val, lbl)| {
                    let s = scope.clone();
                    let st = store.clone();
                    Button::new(lbl)
                        .key(format!("text-clamp-opt-{val}"))
                        .size(ComponentSize::Small)
                        .primary()
                        .plain(clamp_lines != val)
                        .on_press_any(move |_tx| {
                            st.set(&s, LINE_CLAMP_KEY, val);
                        })
                        .build(cx)
                })),
        )
        .child(
            row()
                .w_full()
                .max_w(300.0)
                .min_w(0.0)
                .padding(12.0)
                .radius(theme.border_radius_base)
                .fill(theme.fill_color_light)
                .border(1.0, theme.border_color_lighter)
                .child(
                    Text::new(
                        "The -webkit-line-clamp CSS property allows limiting of the contents of a block to the specified number of lines. Extra words fold gracefully with an ellipsis once the active line limit is reached.",
                    )
                    .key("text-clamp-sample")
                    .tag(TextTag::P)
                    .line_clamp(clamp_lines)
                    .selectable(true)
                    .build(cx),
                ),
        )
}

fn build_override(cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(10.0)
        .child(Text::new("span").key("text-ov-span").selectable(true).build(cx))
        .child(
            Text::new("This is a paragraph.")
                .key("text-ov-p")
                .tag(TextTag::P)
                .selectable(true)
                .build(cx),
        )
        .child(Text::new("Bold").key("text-ov-b").bold().selectable(true).build(cx))
        .child(Text::new("Italic").key("text-ov-i").italic().selectable(true).build(cx))
        .child(
            Text::new("This is")
                .key("text-ov-sub-wrap")
                .selectable(true)
                .child(Text::new("subscript").key("text-ov-sub").sub().size(ComponentSize::Small).build(cx))
                .build(cx),
        )
        .child(
            Text::new("This is")
                .key("text-ov-sup-wrap")
                .selectable(true)
                .child(Text::new("superscript").key("text-ov-sup").sup().size(ComponentSize::Small).build(cx))
                .build(cx),
        )
        .child(
            Text::new("Small")
                .key("text-ov-small")
                .tag(TextTag::Small)
                .selectable(true)
                .build(cx),
        )
        .child(Text::new("Inserted").key("text-ov-ins").ins().selectable(true).build(cx))
        .child(Text::new("Deleted").key("text-ov-del").del().selectable(true).build(cx))
        .child(Text::new("Marked").key("text-ov-mark").mark().selectable(true).build(cx))
        .child(Text::new("Code").key("text-ov-code").code().selectable(true).build(cx))
}

fn build_mixed(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let scope = cx.scope().to_owned();
    let store = cx.store().clone();
    let rating = store.get::<u8>(&scope, MIXED_RATING_KEY).unwrap_or(3);

    let stars = row()
        .gap(2.0)
        .center_y()
        .children((1u8..=5).map(|idx| {
            let active = idx <= rating;
            let s = scope.clone();
            let st = store.clone();
            el().key(format!("text-mixed-star-{idx}"))
                .role("button")
                .label(format!("Rate {idx} of 5"))
                .size(22.0, 22.0)
                .center()
                .radius(theme.border_radius_small)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .hover_fill(theme.fill_color_light)
                .on_press(TxHandler::any(move |_tx| {
                    st.set(&s, MIXED_RATING_KEY, idx);
                }))
                .child(
                    ElIcon::new(if active { &icons::STAR_FILLED } else { &icons::STAR })
                        .size(16.0)
                        .color(if active {
                            theme.warning.base
                        } else {
                            theme.text_color_placeholder
                        })
                        .build(cx),
                )
        }));

    col()
        .w_full()
        .min_w(0.0)
        .gap(12.0)
        .child(
            Text::empty()
                .key("text-mixed-brand")
                .child(
                    ElIcon::new(&icons::ELEMENT_PLUS)
                        .size(15.0)
                        .color(theme.text_color_regular)
                        .build(cx),
                )
                .child(Text::new("Element-Plus").selectable(true).build(cx))
                .build(cx),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(Text::new("Rate").key("text-mixed-rate-label").build(cx))
                .child(stars)
                .child(
                    text(format!("{rating}/5"))
                        .font(theme.font_tabular(theme.font_size_extra_small))
                        .color(theme.text_color_secondary),
                ),
        )
        .child(
            Text::new("This is text mixed icon")
                .key("text-mixed-inline")
                .tag(TextTag::P)
                .child(
                    ElIcon::new(&icons::BELL)
                        .size(15.0)
                        .color(theme.text_color_regular)
                        .build(cx),
                )
                .child(Text::new("and component").selectable(true).build(cx))
                .child(
                    Button::new("Button")
                        .key("text-mixed-btn")
                        .on_press(|st: &mut GalleryState| {
                            st.record_button_click("Text mixed Button")
                        })
                        .build(cx),
                )
                .build(cx),
        )
}

const TEXT_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "new / empty", desc: "Create text node or empty mixed container", ty: "impl Into<String>", default: "-" },
    ApiRow { name: "text_type", desc: "Semantic color (primary/success/warning/danger/info)", ty: "TextType", default: "Default" },
    ApiRow { name: "size", desc: "Font size (Large 16px, Default 14px, Small 12px)", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "truncated", desc: "Single-line ellipsis with auto overflow tooltip", ty: "bool", default: "false" },
    ApiRow { name: "line_clamp", desc: "Max wrapped lines before ellipsis (0 disables)", ty: "u32", default: "None" },
    ApiRow { name: "tag", desc: "Semantic element tag style override", ty: "TextTag", default: "Span" },
    ApiRow { name: "selectable", desc: "Allow text selection and copy (I-beam cursor)", ty: "bool", default: "false" },
    ApiRow { name: "tooltip", desc: "Override overflow tooltip (\"\" suppresses auto tip)", ty: "impl Into<String>", default: "None" },
    ApiRow { name: "w / max_w", desc: "Explicit width or max-width in logical points", ty: "f32", default: "None" },
    ApiRow { name: "child / children", desc: "Inline mixed children (icons, nested Text, buttons)", ty: "El", default: "-" },
    ApiRow { name: "key", desc: "Stable element key", ty: "impl Into<String>", default: "None" },
];

const TEXT_TAG_ROWS: &[ApiRow] = &[
    ApiRow { name: "Span", desc: "Default inline text", ty: "TextTag::Span", default: "default" },
    ApiRow { name: "P", desc: "Wrapping paragraph (flex_wrap in mixed mode)", ty: "TextTag::P", default: "-" },
    ApiRow { name: "Bold", desc: "Bold weight (`.bold()` shorthand)", ty: "TextTag::Bold", default: "-" },
    ApiRow { name: "Italic", desc: "Italic slant (`.italic()` shorthand)", ty: "TextTag::Italic", default: "-" },
    ApiRow { name: "Sub / Sup", desc: "Baseline-shifted sub/superscript (`.sub()` / `.sup()`)", ty: "TextTag::{Sub,Sup}", default: "-" },
    ApiRow { name: "Small", desc: "Extra-small font size (12px in Standard)", ty: "TextTag::Small", default: "-" },
    ApiRow { name: "Ins / Del", desc: "Underline / strikethrough (`.ins()` / `.del()`)", ty: "TextTag::{Ins,Del}", default: "-" },
    ApiRow { name: "Mark", desc: "Highlighted warning-light-8 span (`.mark()`)", ty: "TextTag::Mark", default: "-" },
    ApiRow { name: "Code", desc: "Monospace bordered inline code (`.code()`)", ty: "TextTag::Code", default: "-" },
];
