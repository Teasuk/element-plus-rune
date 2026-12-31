//! Interactive Element Plus `2.14.10` `InputTag` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/input-tag/{basic,max,tag,draggable,delimiter,trigger,size,disabled,clearable,clear-icon,prefix-suffix,collapse}.vue`.

use element_plus_rune::basic::{Button, ButtonType};
use element_plus_rune::form::input_tag::{
    InputTag, InputTagEffect, InputTagTrigger, InputTagType,
};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const TAG_STYLE_KEY: &str = "doc-input-tag/tag-style";
const TRIGGER_KEY: &str = "doc-input-tag/trigger";
const SIZE_TAGS_KEY: &str = "doc-input-tag/size-tags";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TagStyleState {
    tag_type: InputTagType,
    tag_effect: InputTagEffect,
}

impl Default for TagStyleState {
    fn default() -> Self {
        Self {
            tag_type: InputTagType::Primary,
            tag_effect: InputTagEffect::Plain,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct TriggerDemoState {
    trigger: InputTagTrigger,
}

const ALL_TAG_TYPES: [(InputTagType, &str); 5] = [
    (InputTagType::Primary, "primary"),
    (InputTagType::Success, "success"),
    (InputTagType::Info, "info"),
    (InputTagType::Warning, "warning"),
    (InputTagType::Danger, "danger"),
];

const ALL_TAG_EFFECTS: [(InputTagEffect, &str); 3] = [
    (InputTagEffect::Light, "light"),
    (InputTagEffect::Dark, "dark"),
    (InputTagEffect::Plain, "plain"),
];

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "用于输入标签，完整对齐 Element Plus 2.14.10 的数量限制、自定义标签样式、拖拽排序、分隔符、触发键、折叠与清空按钮。"
    } else {
        "Used to input tags, matching Element Plus 2.14.10 max limits, tag types/effects, draggable reordering, delimiters, trigger keys, collapse tooltips, and clearable slots."
    };

    col()
        .key("ep-doc-input-tag")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "input-tag-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Press Enter to add a tag; press Backspace on empty input to remove the last tag.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "input-tag-demo-max",
            if is_zh { "最大数量 (max)" } else { "Max" },
            "Limit the number of tags that can be entered (`max(3)`).",
            build_max(cx),
            cx,
        ))
        .child(demo_card(
            "input-tag-demo-tag",
            if is_zh { "自定义标签 (tag)" } else { "Custom Tag" },
            "Switch between all 5 semantic tag types and 3 visual effects, with a custom `#tag` icon slot.",
            build_tag(cx),
            cx,
        ))
        .child(demo_card(
            "input-tag-demo-draggable",
            if is_zh { "可拖拽排序 (draggable)" } else { "Draggable" },
            "Drag any tag chip to reorder; press Escape while dragging to cancel cleanly.",
            build_draggable(cx),
            cx,
        ))
        .child(demo_card(
            "input-tag-demo-delimiter",
            if is_zh { "分隔符 (delimiter)" } else { "Delimiter" },
            "Add tags automatically when `,` is matched, combined with drag reordering.",
            build_delimiter(cx),
            cx,
        ))
        .child(demo_card(
            "input-tag-demo-trigger",
            if is_zh { "触发键 (trigger)" } else { "Trigger" },
            "Toggle between `Enter` and `Space` keys to commit pending input.",
            build_trigger(cx),
            cx,
        ))
        .child(demo_card(
            "input-tag-demo-size",
            if is_zh { "尺寸 (size)" } else { "Sizes" },
            "Large (40px), Default (32px), and Small (24px) synchronized through shared store state.",
            build_size(cx),
            cx,
        ))
        .child(demo_card(
            "input-tag-demo-disabled",
            if is_zh { "禁用状态 (disabled)" } else { "Disabled" },
            "Prevents adding, removing, reordering, or clearing tags.",
            build_disabled(cx),
            cx,
        ))
        .child(demo_card(
            "input-tag-demo-clearable",
            if is_zh { "可清空 (clearable)" } else { "Clearable" },
            "Hover or focus to reveal the clear button (`FieldClearButton`).",
            build_clearable(cx),
            cx,
        ))
        .child(demo_card(
            "input-tag-demo-clear-icon",
            if is_zh { "自定义清空图标 (clear-icon)" } else { "Clear Icon" },
            "Replace the default `CircleClose` glyph with `CloseBold`.",
            build_clear_icon(cx),
            cx,
        ))
        .child(demo_card(
            "input-tag-demo-prefix-suffix",
            if is_zh { "前缀与后缀 (prefix-suffix)" } else { "Prefix and Suffix" },
            "Add leading `#prefix` and trailing `#suffix` icon slots alongside `clearable`.",
            build_prefix_suffix(cx),
            cx,
        ))
        .child(demo_card(
            "input-tag-demo-collapse",
            if is_zh { "折叠标签 (collapse)" } else { "Collapse tags" },
            "Collapse overflowing tags into a `+ N` pill with optional interactive tooltip popover and `max_collapse_tags`.",
            build_collapse(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "InputTag 属性" } else { "InputTag Attributes" },
            INPUT_TAG_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "max" => build_max(cx),
        "tag" => build_tag(cx),
        "draggable" => build_draggable(cx),
        "delimiter" => build_delimiter(cx),
        "trigger" => build_trigger(cx),
        "size" => build_size(cx),
        "disabled" => build_disabled(cx),
        "clearable" => build_clearable(cx),
        "clear-icon" => build_clear_icon(cx),
        "prefix-suffix" => build_prefix_suffix(cx),
        "collapse" => build_collapse(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    InputTag::new()
        .key("it-demo-basic")
        .placeholder("Please input")
        .aria_label("Please click the Enter key after input")
        .build(cx)
}

fn build_max(cx: &UiCtx) -> El {
    InputTag::new()
        .key("it-demo-max")
        .max(3)
        .placeholder("enter up to 3 tags")
        .build(cx)
}

fn build_tag(cx: &UiCtx) -> El {
    let store = cx.store();
    let scope = cx.scope();
    let cfg = store.get_or_insert_with(scope, TAG_STYLE_KEY, TagStyleState::default);

    let type_bar = row()
        .flex_wrap()
        .gap(6.0)
        .children(ALL_TAG_TYPES.iter().map(|&(ty, label)| {
            let active = cfg.tag_type == ty;
            let st = store.clone();
            let sc = scope.to_owned();
            Button::new(label)
                .key(format!("it-tag-type-{label}"))
                .size(ComponentSize::Small)
                .button_type(if active {
                    ButtonType::Primary
                } else {
                    ButtonType::Default
                })
                .plain(!active)
                .on_press_any(move |_| {
                    st.update(&sc, TAG_STYLE_KEY, TagStyleState::default, |entry| {
                        entry.tag_type = ty;
                    });
                })
                .build(cx)
        }));

    let effect_bar = row()
        .flex_wrap()
        .gap(6.0)
        .children(ALL_TAG_EFFECTS.iter().map(|&(eff, label)| {
            let active = cfg.tag_effect == eff;
            let st = store.clone();
            let sc = scope.to_owned();
            Button::new(label)
                .key(format!("it-tag-eff-{label}"))
                .size(ComponentSize::Small)
                .button_type(if active {
                    ButtonType::Primary
                } else {
                    ButtonType::Default
                })
                .plain(!active)
                .on_press_any(move |_| {
                    st.update(&sc, TAG_STYLE_KEY, TagStyleState::default, |entry| {
                        entry.tag_effect = eff;
                    });
                })
                .build(cx)
        }));

    col()
        .w_full()
        .gap(12.0)
        .child(row().flex_wrap().gap(12.0).center_y().child(type_bar).child(effect_bar))
        .child(
            InputTag::new()
                .key("it-demo-tag")
                .default_value(vec!["tag1".into(), "tag2".into(), "tag3".into()])
                .tag_type(cfg.tag_type)
                .tag_effect(cfg.tag_effect)
                .placeholder("Please input")
                .tag_slot(|val, _idx, inner_cx, fg| {
                    row()
                        .center_y()
                        .gap(4.0)
                        .child(
                            ElIcon::new(&icons::ELEMENT_PLUS)
                                .size(12.0)
                                .color(fg)
                                .build(inner_cx),
                        )
                        .child(
                            text(val.to_owned())
                                .font(inner_cx.theme().font_extra_small())
                                .color(fg),
                        )
                })
                .build(cx),
        )
}

fn build_draggable(cx: &UiCtx) -> El {
    InputTag::new()
        .key("it-demo-draggable")
        .default_value(vec!["tag1".into(), "tag2".into(), "tag3".into()])
        .draggable(true)
        .placeholder("Please input")
        .build(cx)
}

fn build_delimiter(cx: &UiCtx) -> El {
    InputTag::new()
        .key("it-demo-delimiter")
        .draggable(true)
        .delimiter(",")
        .placeholder("Try to separate words with ,")
        .build(cx)
}

fn build_trigger(cx: &UiCtx) -> El {
    let store = cx.store();
    let scope = cx.scope();
    let st_val = store.get_or_insert_with(scope, TRIGGER_KEY, || TriggerDemoState {
        trigger: InputTagTrigger::Space,
    });

    let toggle = row()
        .gap(6.0)
        .children(
            [
                (InputTagTrigger::Enter, "Enter"),
                (InputTagTrigger::Space, "Space"),
            ]
            .into_iter()
            .map(|(trig, label)| {
                let active = st_val.trigger == trig;
                let st = store.clone();
                let sc = scope.to_owned();
                Button::new(label)
                    .key(format!("it-trigger-{label}"))
                    .size(ComponentSize::Small)
                    .button_type(if active {
                        ButtonType::Primary
                    } else {
                        ButtonType::Default
                    })
                    .plain(!active)
                    .on_press_any(move |_| {
                        st.update(&sc, TRIGGER_KEY, TriggerDemoState::default, |entry| {
                            entry.trigger = trig;
                        });
                    })
                    .build(cx)
            }),
        );

    col()
        .w_full()
        .gap(12.0)
        .child(toggle)
        .child(
            InputTag::new()
                .key("it-demo-trigger")
                .trigger(st_val.trigger)
                .placeholder("Please input")
                .build(cx),
        )
}

fn build_size(cx: &UiCtx) -> El {
    let store = cx.store();
    let scope = cx.scope();
    let shared_tags = store.get_or_insert_with(scope, SIZE_TAGS_KEY, Vec::<String>::new);

    let make_size = |k: &str, sz: ComponentSize| {
        let st = store.clone();
        let sc = scope.to_owned();
        InputTag::new()
            .key(k)
            .size(sz)
            .model_value(shared_tags.clone())
            .placeholder("Please input")
            .on_change_any(move |tags, _| {
                st.set(&sc, SIZE_TAGS_KEY, tags);
            })
            .build(cx)
    };

    col()
        .w_full()
        .gap(10.0)
        .child(make_size("it-demo-size-lg", ComponentSize::Large))
        .child(make_size("it-demo-size-def", ComponentSize::Default))
        .child(make_size("it-demo-size-sm", ComponentSize::Small))
}

fn build_disabled(cx: &UiCtx) -> El {
    InputTag::new()
        .key("it-demo-disabled")
        .default_value(vec!["tag1".into(), "tag2".into(), "tag3".into()])
        .disabled(true)
        .placeholder("Please input")
        .build(cx)
}

fn build_clearable(cx: &UiCtx) -> El {
    InputTag::new()
        .key("it-demo-clearable")
        .default_value(vec!["tag1".into(), "tag2".into(), "tag3".into()])
        .clearable(true)
        .placeholder("Please input")
        .build(cx)
}

fn build_clear_icon(cx: &UiCtx) -> El {
    InputTag::new()
        .key("it-demo-clear-icon")
        .default_value(vec!["custom".into(), "clear".into(), "icon".into()])
        .clearable(true)
        .clear_icon(&icons::CLOSE_BOLD)
        .placeholder("Custom clear icon")
        .build(cx)
}

fn build_prefix_suffix(cx: &UiCtx) -> El {
    InputTag::new()
        .key("it-demo-prefix-suffix")
        .clearable(true)
        .placeholder("Please input")
        .prefix(Slot::render(|inner_cx| {
            ElIcon::new(&icons::ELEMENT_PLUS)
                .size(14.0)
                .color(inner_cx.theme().text_color_placeholder)
                .build(inner_cx)
        }))
        .suffix(Slot::render(|inner_cx| {
            ElIcon::new(&icons::SEARCH)
                .size(14.0)
                .color(inner_cx.theme().text_color_placeholder)
                .build(inner_cx)
        }))
        .build(cx)
}

fn build_collapse(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let sample = vec![
        "tag1".to_owned(),
        "tag2".to_owned(),
        "tag3".to_owned(),
        "tag4".to_owned(),
        "tag5".to_owned(),
    ];

    col()
        .w_full()
        .gap(10.0)
        .child(
            text("use collapse-tags")
                .font(theme.font_sm())
                .color(theme.text_color_secondary),
        )
        .child(
            InputTag::new()
                .key("it-demo-collapse-basic")
                .default_value(sample.clone())
                .collapse_tags(true)
                .placeholder("Please input")
                .aria_label("Please click the Enter key after input")
                .build(cx),
        )
        .child(
            text("use collapse-tags-tooltip")
                .font(theme.font_sm())
                .color(theme.text_color_secondary),
        )
        .child(
            InputTag::new()
                .key("it-demo-collapse-tooltip")
                .default_value(sample.clone())
                .collapse_tags(true)
                .collapse_tags_tooltip(true)
                .placeholder("Please input")
                .aria_label("Please click the Enter key after input")
                .build(cx),
        )
        .child(
            text("use max-collapse-tags (3)")
                .font(theme.font_sm())
                .color(theme.text_color_secondary),
        )
        .child(
            InputTag::new()
                .key("it-demo-collapse-max")
                .default_value(sample)
                .collapse_tags(true)
                .collapse_tags_tooltip(true)
                .max_collapse_tags(3)
                .placeholder("Please input")
                .aria_label("Please click the Enter key after input")
                .build(cx),
        )
}

const INPUT_TAG_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "model_value", desc: "Controlled tag list (omit for uncontrolled store state)", ty: "Vec<String>", default: "None" },
    ApiRow { name: "default_value", desc: "Initial uncontrolled tags", ty: "Vec<String>", default: "[]" },
    ApiRow { name: "max", desc: "Maximum number of tags that can be entered", ty: "Option<usize>", default: "None" },
    ApiRow { name: "tag_type", desc: "Semantic tag color type", ty: "InputTagType", default: "Info" },
    ApiRow { name: "tag_effect", desc: "Visual tag style (`Light`, `Dark`, `Plain`)", ty: "InputTagEffect", default: "Light" },
    ApiRow { name: "effect", desc: "Collapse tooltip theme (`Light`, `Dark`)", ty: "Effect", default: "Light" },
    ApiRow { name: "trigger", desc: "Key that commits pending input (`Enter`, `Space`)", ty: "InputTagTrigger", default: "Enter" },
    ApiRow { name: "draggable", desc: "Whether tag chips can be dragged to reorder", ty: "bool", default: "false" },
    ApiRow { name: "delimiter", desc: "Split input into tags when delimiter matches", ty: "InputTagDelimiter", default: "None" },
    ApiRow { name: "size", desc: "Component height (`Large 40 / Default 32 / Small 24`)", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "clearable", desc: "Show clear button on hover or focus", ty: "bool", default: "false" },
    ApiRow { name: "clear_icon", desc: "Custom clear button icon", ty: "IconSource", default: "CIRCLE_CLOSE" },
    ApiRow { name: "disabled", desc: "Disable input, removal, reorder, and clear (inherits FormScope)", ty: "Option<bool>", default: "None" },
    ApiRow { name: "readonly", desc: "Make tag list read-only while focusable", ty: "bool", default: "false" },
    ApiRow { name: "save_on_blur", desc: "Save pending input as a tag when blurred", ty: "bool", default: "true" },
    ApiRow { name: "collapse_tags", desc: "Collapse overflow tags into a `+ N` pill", ty: "bool", default: "false" },
    ApiRow { name: "collapse_tags_tooltip", desc: "Show hidden tags inside an interactive tooltip", ty: "bool", default: "false" },
    ApiRow { name: "max_collapse_tags", desc: "Max visible tags before collapsing", ty: "usize", default: "1" },
    ApiRow { name: "prefix / suffix", desc: "Leading and trailing icon/content slots", ty: "Slot", default: "None" },
    ApiRow { name: "tag_slot", desc: "Custom tag content renderer (`#tag` slot)", ty: "Fn(&str, usize, &UiCtx, Color) -> El", default: "None" },
];
