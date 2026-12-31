//! Interactive Element Plus `2.14.10` `Tag` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/tag/{basic,removable,editable,theme,sizes,rounded,checkable}.vue`.

use std::rc::Rc;

use element_plus_rune::basic::Button;
use element_plus_rune::data::tag::{CheckTag, Tag, TagEffect, TagType};
use element_plus_rune::form::Input;
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, TxHandler, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const REMOVABLE_STORE_KEY: &str = "ep-gallery/tag/removable";
const EDITABLE_STORE_KEY: &str = "ep-gallery/tag/editable";
const EDITABLE_INPUT_KEY: &str = "ep-gallery-tag-editable-input";

const ALL_TAGS: [(TagType, &str); 5] = [
    (TagType::Primary, "Tag 1"),
    (TagType::Success, "Tag 2"),
    (TagType::Info, "Tag 3"),
    (TagType::Warning, "Tag 4"),
    (TagType::Danger, "Tag 5"),
];

const ALL_EFFECTS: [(TagEffect, &str); 3] = [
    (TagEffect::Dark, "Dark"),
    (TagEffect::Light, "Light"),
    (TagEffect::Plain, "Plain"),
];

#[derive(Clone, Debug)]
struct RemovableState {
    items: Vec<(u64, TagType, String)>,
}

impl Default for RemovableState {
    fn default() -> Self {
        Self {
            items: ALL_TAGS
                .iter()
                .enumerate()
                .map(|(i, &(ty, name))| (i as u64, ty, name.to_owned()))
                .collect(),
        }
    }
}

#[derive(Clone, Debug)]
struct EditableState {
    items: Vec<(u64, String)>,
    next_id: u64,
    input_visible: bool,
    input_value: String,
}

impl Default for EditableState {
    fn default() -> Self {
        Self {
            items: vec![
                (1, "Tag 1".to_owned()),
                (2, "Tag 2".to_owned()),
                (3, "Tag 3".to_owned()),
            ],
            next_id: 4,
            input_visible: false,
            input_value: String::new(),
        }
    }
}

impl EditableState {
    fn commit_pending(&mut self) {
        if !self.input_visible {
            return;
        }
        let trimmed = self.input_value.trim().to_owned();
        if !trimmed.is_empty() {
            let id = self.next_id;
            self.next_id += 1;
            self.items.push((id, trimmed));
        }
        self.input_visible = false;
        self.input_value.clear();
    }
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "用于标记和选择，完整对齐 Element Plus 2.14.10 的 5 种语义色、Dark/Light/Plain 主题、尺寸、圆角、可移除、动态编辑与可选中标签。"
    } else {
        "Used for marking and selection, matching Element Plus 2.14.10 semantic types, Dark/Light/Plain effects, sizes, rounded pills, removable chips, dynamic editing, and CheckTag."
    };

    col()
        .key("ep-doc-tag")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "tag-demo-basic",
            if is_zh {
                "基础用法 (basic)"
            } else {
                "Basic usage"
            },
            "Semantic tags in primary, success, info, warning, and danger types.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "tag-demo-removable",
            if is_zh {
                "可移除标签 (removable)"
            } else {
                "Removable Tag"
            },
            "Closable tags with lazy locale aria labels and one-click restore when items are dismissed.",
            build_removable(cx),
            cx,
        ))
        .child(demo_card(
            "tag-demo-editable",
            if is_zh {
                "动态编辑标签 (editable)"
            } else {
                "Edit Dynamically"
            },
            "Click `+ New Tag` to open an inline small input; press Enter or blur to commit a new tag.",
            build_editable(cx),
            cx,
        ))
        .child(demo_card(
            "tag-demo-theme",
            if is_zh {
                "主题 (theme)"
            } else {
                "Theme"
            },
            "Tag provides three visual themes: Dark, Light (default), and Plain.",
            build_theme(cx),
            cx,
        ))
        .child(demo_card(
            "tag-demo-sizes",
            if is_zh {
                "不同尺寸 (sizes)"
            } else {
                "Sizes"
            },
            "Official Element Plus tag heights: Large (32px), Default (24px), and Small (20px).",
            build_sizes(cx),
            cx,
        ))
        .child(demo_card(
            "tag-demo-rounded",
            if is_zh {
                "圆形标签 (rounded)"
            } else {
                "Rounded"
            },
            "Pill-rounded tags across Dark, Light, and Plain effects.",
            build_rounded(cx),
            cx,
        ))
        .child(demo_card(
            "tag-demo-checkable",
            if is_zh {
                "可选中的标签 (checkable)"
            } else {
                "Checkable tag"
            },
            "Interactive `CheckTag` controls with uncontrolled `WidgetStore` state, semantic types, and disabled styling.",
            build_checkable(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Tag 属性" } else { "Tag Attributes" },
            TAG_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh {
                "CheckTag 属性"
            } else {
                "CheckTag Attributes"
            },
            CHECK_TAG_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "removable" => build_removable(cx),
        "editable" => build_editable(cx),
        "theme" => build_theme(cx),
        "sizes" => build_sizes(cx),
        "rounded" => build_rounded(cx),
        "checkable" => build_checkable(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .children(ALL_TAGS.iter().enumerate().map(|(i, &(ty, label))| {
            Tag::new(label)
                .key(format!("tag-basic-{i}"))
                .tag_type(ty)
                .build(cx)
        }))
}

fn build_removable(cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let state = cx
        .store()
        .get::<RemovableState>(cx.scope(), REMOVABLE_STORE_KEY)
        .unwrap_or_default();

    let mut chips = row().w_full().flex_wrap().gap(8.0).center_y();
    for (id, ty, name) in &state.items {
        let item_id = *id;
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        chips = chips.child(
            Tag::new(name.clone())
                .key(format!("tag-rem-{item_id}"))
                .tag_type(*ty)
                .closable(true)
                .visible(true)
                .on_close_any(move |_| {
                    store.update_in_place(
                        &scope,
                        REMOVABLE_STORE_KEY,
                        RemovableState::default,
                        |st| st.items.retain(|(existing, _, _)| *existing != item_id),
                    );
                })
                .build(cx),
        );
    }

    let mut root = col().w_full().gap(10.0).child(chips);
    if state.items.len() < ALL_TAGS.len() {
        let store_reset = cx.store().clone();
        let scope_reset = cx.scope().to_owned();
        root = root.child(
            row().child(
                Button::new(if is_zh { "恢复标签" } else { "Restore tags" })
                    .key("tag-rem-restore")
                    .size(ComponentSize::Small)
                    .primary()
                    .plain(true)
                    .icon(&icons::REFRESH)
                    .on_press_any(move |_| {
                        let _ = store_reset.remove::<RemovableState>(&scope_reset, REMOVABLE_STORE_KEY);
                    })
                    .build(cx),
            ),
        );
    }
    root
}

fn build_editable(cx: &UiCtx) -> El {
    let state = cx
        .store()
        .get::<EditableState>(cx.scope(), EDITABLE_STORE_KEY)
        .unwrap_or_default();

    let mut line = row().w_full().flex_wrap().gap(8.0).center_y();
    for (id, label) in &state.items {
        let item_id = *id;
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        line = line.child(
            Tag::new(label.clone())
                .key(format!("tag-edit-item-{item_id}"))
                .closable(true)
                .visible(true)
                .on_close_any(move |_| {
                    store.update_in_place(
                        &scope,
                        EDITABLE_STORE_KEY,
                        EditableState::default,
                        |st| st.items.retain(|(existing, _)| *existing != item_id),
                    );
                })
                .build(cx),
        );
    }

    if state.input_visible {
        let st_in = cx.store().clone();
        let sc_in = cx.scope().to_owned();
        let st_sub = cx.store().clone();
        let sc_sub = cx.scope().to_owned();
        let st_blur = cx.store().clone();
        let sc_blur = cx.scope().to_owned();

        let input = Input::new(EDITABLE_INPUT_KEY)
            .size(ComponentSize::Small)
            .width(96.0)
            .value(state.input_value.clone())
            .on_input_handler(Rc::new(move |_, val, _| {
                let next = val.to_owned();
                st_in.update_in_place(
                    &sc_in,
                    EDITABLE_STORE_KEY,
                    EditableState::default,
                    |st| st.input_value = next.clone(),
                );
            }))
            .on_submit_handler(TxHandler::any(move |_| {
                st_sub.update_in_place(
                    &sc_sub,
                    EDITABLE_STORE_KEY,
                    EditableState::default,
                    EditableState::commit_pending,
                );
            }))
            .on_blur_handler(TxHandler::any(move |_| {
                st_blur.update_in_place(
                    &sc_blur,
                    EDITABLE_STORE_KEY,
                    EditableState::default,
                    EditableState::commit_pending,
                );
            }))
            .build(cx);
        line = line.child(input);
    } else {
        let store_add = cx.store().clone();
        let scope_add = cx.scope().to_owned();
        line = line.child(
            Button::new("+ New Tag")
                .key("tag-edit-new-btn")
                .size(ComponentSize::Small)
                .on_press_any(move |tx| {
                    store_add.update_in_place(
                        &scope_add,
                        EDITABLE_STORE_KEY,
                        EditableState::default,
                        |st| {
                            st.input_visible = true;
                            st.input_value.clear();
                        },
                    );
                    tx.focus(EDITABLE_INPUT_KEY, false);
                })
                .build(cx),
        );
    }

    line
}

fn build_theme(cx: &UiCtx) -> El {
    let theme = cx.theme();
    col()
        .w_full()
        .gap(16.0)
        .children(ALL_EFFECTS.iter().map(|&(effect, title)| {
            row()
                .key(format!("tag-theme-row-{title}"))
                .w_full()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    text(title)
                        .w(44.0)
                        .font(theme.font_sm())
                        .color(theme.text_color_regular),
                )
                .children(ALL_TAGS.iter().enumerate().map(|(i, &(ty, label))| {
                    Tag::new(label)
                        .key(format!("tag-theme-{title}-{i}"))
                        .tag_type(ty)
                        .effect(effect)
                        .build(cx)
                }))
        }))
}

fn build_sizes(cx: &UiCtx) -> El {
    row()
        .w_full()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(
            Tag::new("Large")
                .key("tag-size-lg")
                .size(ComponentSize::Large)
                .build(cx),
        )
        .child(
            Tag::new("Default")
                .key("tag-size-md")
                .size(ComponentSize::Default)
                .build(cx),
        )
        .child(
            Tag::new("Small")
                .key("tag-size-sm")
                .size(ComponentSize::Small)
                .build(cx),
        )
}

fn build_rounded(cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(16.0)
        .children(ALL_EFFECTS.iter().map(|&(effect, title)| {
            row()
                .key(format!("tag-round-row-{title}"))
                .w_full()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .children(ALL_TAGS.iter().enumerate().map(|(i, &(ty, label))| {
                    Tag::new(label)
                        .key(format!("tag-round-{title}-{i}"))
                        .tag_type(ty)
                        .effect(effect)
                        .round(true)
                        .build(cx)
                }))
        }))
}

fn build_checkable(cx: &UiCtx) -> El {
    col()
        .w_full()
        .gap(16.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    CheckTag::new("Checked")
                        .key("ct-basic-checked")
                        .default_checked(true)
                        .build(cx),
                )
                .child(
                    CheckTag::new("Toggle me")
                        .key("ct-basic-toggle")
                        .build(cx),
                )
                .child(
                    CheckTag::new("Disabled")
                        .key("ct-basic-disabled")
                        .disabled(true)
                        .build(cx),
                ),
        )
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .children(ALL_TAGS.iter().enumerate().map(|(i, &(ty, label))| {
                    CheckTag::new(label)
                        .key(format!("ct-typed-{i}"))
                        .tag_type(ty)
                        .default_checked(true)
                        .build(cx)
                }))
                .child(
                    CheckTag::new("Tag 6")
                        .key("ct-typed-disabled")
                        .success()
                        .default_checked(true)
                        .disabled(true)
                        .build(cx),
                ),
        )
}

const TAG_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "tag_type", desc: "Semantic color type of Tag", ty: "TagType", default: "Primary" },
    ApiRow { name: "effect", desc: "Visual theme (Dark, Light, Plain)", ty: "TagEffect", default: "Light" },
    ApiRow { name: "size", desc: "Tag height (Large 32px, Default 24px, Small 20px)", ty: "ComponentSize", default: "Default" },
    ApiRow { name: "closable", desc: "Whether Tag can be closed", ty: "bool", default: "false" },
    ApiRow { name: "disable_transitions", desc: "Whether to disable transitions", ty: "bool", default: "false" },
    ApiRow { name: "hit", desc: "Whether Tag has a highlighted semantic border", ty: "bool", default: "false" },
    ApiRow { name: "round", desc: "Whether Tag uses pill-rounded corners", ty: "bool", default: "false" },
    ApiRow { name: "color", desc: "Background color override", ty: "Option<Color>", default: "None" },
    ApiRow { name: "visible", desc: "Controlled visibility (uncontrolled via WidgetStore when None)", ty: "Option<bool>", default: "None" },
    ApiRow { name: "on_close", desc: "Triggered when the close button is clicked", ty: "TxHandler", default: "—" },
    ApiRow { name: "on_click", desc: "Triggered when the Tag body is clicked", ty: "TxHandler", default: "—" },
];

const CHECK_TAG_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "tag_type", desc: "Semantic color type of CheckTag", ty: "TagType", default: "Primary" },
    ApiRow { name: "checked", desc: "Controlled checked state", ty: "Option<bool>", default: "None" },
    ApiRow { name: "default_checked", desc: "Initial checked state when uncontrolled", ty: "bool", default: "false" },
    ApiRow { name: "disabled", desc: "Whether the CheckTag is disabled", ty: "bool", default: "false" },
    ApiRow { name: "on_change", desc: "Triggered with next boolean when toggled", ty: "CheckTagChangeFn", default: "—" },
];
