//! Interactive Element Plus `2.14.10` `Mention` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/mention/{basic,textarea,prefix,whole,label,loading,form,props}.vue`.

use element_plus_rune::basic::Button;
use element_plus_rune::form::mention::{Mention, MentionOption, MentionType};
use element_plus_rune::prelude::*;
use rune::{Color, El, TxHandler, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const DEMO_USERS: [&str; 4] = ["Fuphoenixes", "kooriookami", "Jeremy", "btea"];
const DEMO_TAGS: [&str; 3] = ["1.0", "2.0", "3.0"];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct PrefixDemoState {
    prefix: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct LoadingDemoState {
    loading: bool,
    pattern: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct FormDemoState {
    name: String,
    desc: String,
    name_err: Option<String>,
    desc_err: Option<String>,
    submitted: bool,
}

fn user_options() -> Vec<MentionOption> {
    DEMO_USERS.iter().map(|&u| MentionOption::new(u)).collect()
}

fn options_for_prefix(prefix: &str) -> Vec<MentionOption> {
    match prefix {
        "#" => DEMO_TAGS.iter().map(|&t| MentionOption::new(t)).collect(),
        _ => user_options(),
    }
}

fn is_whole_mock(pattern: &str, prefix: &str) -> bool {
    match prefix {
        "@" => DEMO_USERS.contains(&pattern),
        "#" => DEMO_TAGS.contains(&pattern),
        _ => false,
    }
}

pub fn render(route: &RouteMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "用于在输入中提及某人或某事，支持多前缀触发、整体删除、自定义标签、异步加载与字段校验。"
    } else {
        "Used to mention someone or something in an input, matching Element Plus 2.14.10 multi-prefix triggers, whole deletion, custom labels, loading states, and form validation."
    };

    col()
        .key("ep-doc-mention")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "mention-demo-basic",
            if is_zh {
                "基础用法 (basic)"
            } else {
                "Basic usage"
            },
            "Prefilled with `@` so focusing immediately opens the suggestion listbox.",
            build_basic(s, cx),
            cx,
        ))
        .child(demo_card(
            "mention-demo-textarea",
            if is_zh {
                "文本域 (textarea)"
            } else {
                "Textarea"
            },
            "Multi-line `MentionType::Textarea` mode supporting mentions across wrapped lines.",
            build_textarea(s, cx),
            cx,
        ))
        .child(demo_card(
            "mention-demo-prefix",
            if is_zh {
                "自定义触发字段 (prefix)"
            } else {
                "Customize trigger prefix"
            },
            "Type `@` to mention people or `#` to mention release tags.",
            build_prefix(s, cx),
            cx,
        ))
        .child(demo_card(
            "mention-demo-whole",
            if is_zh {
                "整体删除 (whole)"
            } else {
                "Whole deletion"
            },
            "Press Backspace immediately after a completed mention and trailing space to remove it as one token.",
            build_whole(s, cx),
            cx,
        ))
        .child(demo_card(
            "mention-demo-label",
            if is_zh {
                "自定义标签 (label)"
            } else {
                "Customize label"
            },
            "Custom `label_renderer` pairing avatar badges with option values.",
            build_label(s, cx),
            cx,
        ))
        .child(demo_card(
            "mention-demo-loading",
            if is_zh {
                "加载中 (loading)"
            } else {
                "Loading"
            },
            "Toggle loading state to inspect the circular spinner and localized `cx.locale().mention.loading` copy.",
            build_loading(s, cx),
            cx,
        ))
        .child(demo_card(
            "mention-demo-form",
            if is_zh {
                "表单校验 (form)"
            } else {
                "Form integration"
            },
            "Interactive `name` and `desc` fields with required validation, Submit, and Reset actions.",
            build_form(s, cx),
            cx,
        ))
        .child(demo_card(
            "mention-demo-props",
            if is_zh {
                "自定义选项属性映射 (props)"
            } else {
                "Customize option props"
            },
            "Maps `{ name, id, unable }` records into `MentionOption` with disabled entries skipped by Arrow keys.",
            build_props(s, cx),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "Mention 属性"
            } else {
                "Mention Attributes"
            },
            MENTION_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(s, cx),
        "textarea" => build_textarea(s, cx),
        "prefix" => build_prefix(s, cx),
        "whole" => build_whole(s, cx),
        "label" => build_label(s, cx),
        "loading" => build_loading(s, cx),
        "form" => build_form(s, cx),
        "props" => build_props(s, cx),
        _ => return None,
    })
}

fn build_basic(_s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let w = 320.0_f32.min((theme.viewport_width - 80.0).max(200.0));
    Mention::new()
        .key("doc-mention-basic")
        .default_value("@")
        .options(user_options())
        .width(w)
        .placeholder("Please input")
        .clearable(true)
        .build(cx)
}

fn build_textarea(_s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let w = 320.0_f32.min((theme.viewport_width - 80.0).max(200.0));
    Mention::new()
        .key("doc-mention-textarea")
        .mention_type(MentionType::Textarea)
        .rows(3)
        .options(user_options())
        .width(w)
        .placeholder("Please input")
        .build(cx)
}

fn build_prefix(_s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let key = "doc-mention-prefix";
    let st = store.get_or_insert_with(&scope, key, || PrefixDemoState {
        prefix: String::from("@"),
    });
    let w = 320.0_f32.min((theme.viewport_width - 80.0).max(200.0));

    let upd_store = store.clone();
    let upd_scope = scope.clone();
    col()
        .w_full()
        .gap(8.0)
        .child(
            Mention::new()
                .key(key)
                .prefixes(["@", "#"])
                .options(options_for_prefix(&st.prefix))
                .width(w)
                .placeholder("input @ to mention people, # to mention tag")
                .on_search_any(move |_, _pattern, prefix, _| {
                    let p = prefix.to_owned();
                    upd_store.update(&upd_scope, key, PrefixDemoState::default, |cur| {
                        cur.prefix = p;
                    });
                })
                .build(cx),
        )
        .child(
            text(format!("Active prefix: {}", st.prefix))
                .font(theme.font_extra_small())
                .color(theme.text_color_secondary),
        )
}

fn build_whole(_s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let key2 = "doc-mention-whole-2";
    let st2 = store.get_or_insert_with(&scope, key2, || PrefixDemoState {
        prefix: String::from("@"),
    });
    let w = 320.0_f32.min((theme.viewport_width - 80.0).max(200.0));

    let upd_store = store.clone();
    let upd_scope = scope.clone();
    col()
        .w_full()
        .gap(12.0)
        .child(
            Mention::new()
                .key("doc-mention-whole-1")
                .whole(true)
                .options(user_options())
                .width(w)
                .placeholder("Please input")
                .build(cx),
        )
        .child(el().w_full().h(1.0).fill(theme.border_color_lighter))
        .child(
            Mention::new()
                .key(key2)
                .prefixes(["@", "#"])
                .whole(true)
                .check_is_whole(is_whole_mock)
                .options(options_for_prefix(&st2.prefix))
                .width(w)
                .placeholder("input @ to mention people, # to mention tag")
                .on_search_any(move |_, _pattern, prefix, _| {
                    let p = prefix.to_owned();
                    upd_store.update(&upd_scope, key2, PrefixDemoState::default, |cur| {
                        cur.prefix = p;
                    });
                })
                .build(cx),
        )
}

fn build_label(_s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let w = 320.0_f32.min((theme.viewport_width - 80.0).max(200.0));
    let palette_hex: [u32; 4] = [0x409EFF, 0x67C23A, 0xE6A23C, 0xF56C6C];
    let opts: Vec<MentionOption> = DEMO_USERS
        .iter()
        .enumerate()
        .map(|(i, &u)| {
            MentionOption::new(u).extra(format!("{:06X}", palette_hex[i % palette_hex.len()]))
        })
        .collect();

    Mention::new()
        .key("doc-mention-label")
        .options(opts)
        .width(w)
        .placeholder("Please input")
        .label_renderer(|opt, _idx, c| {
            let t = c.theme();
            let bg = opt
                .extra
                .as_deref()
                .and_then(|s| element_plus_rune::types::parse_hex(&format!("#{s}")))
                .unwrap_or(t.primary.base);
            let initial = opt
                .value
                .chars()
                .next()
                .map(|ch| ch.to_ascii_uppercase().to_string())
                .unwrap_or_default();
            row()
                .gap(6.0)
                .center_y()
                .min_w(0.0)
                .child(
                    el().size(22.0, 22.0)
                        .radius(11.0)
                        .fill(bg)
                        .center()
                        .shrink_by(0.0)
                        .child(
                            text(initial)
                                .font(t.font_extra_small())
                                .color(Color::WHITE),
                        ),
                )
                .child(
                    text(opt.display_label().to_owned())
                        .font(t.font_base())
                        .color(t.text_color_regular)
                        .truncate()
                        .shrink_by(0.0)
                        .clip_x(),
                )
        })
        .build(cx)
}

fn build_loading(_s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let key = "doc-mention-loading";
    let st = store.get_or_insert_with(&scope, key, LoadingDemoState::default);
    let w = 320.0_f32.min((theme.viewport_width - 80.0).max(200.0));

    let opts: Vec<MentionOption> = DEMO_USERS
        .iter()
        .map(|&u| MentionOption::new(format!("{}{}", st.pattern, u)))
        .collect();

    let tog_store = store.clone();
    let tog_scope = scope.clone();
    let srch_store = store.clone();
    let srch_scope = scope.clone();

    col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    Mention::new()
                        .key(key)
                        .default_value("@")
                        .loading(st.loading)
                        .options(opts)
                        .width(w)
                        .placeholder("Please input")
                        .on_search_any(move |_, pat, _pfx, _| {
                            let next_pat = pat.to_owned();
                            srch_store.update(
                                &srch_scope,
                                key,
                                LoadingDemoState::default,
                                |cur| {
                                    cur.pattern = next_pat;
                                },
                            );
                        })
                        .build(cx),
                )
                .child(
                    Button::new(if st.loading {
                        "Stop Loading"
                    } else {
                        "Toggle Loading"
                    })
                    .key("doc-mention-loading-toggle")
                    .primary()
                    .plain(true)
                    .size(ComponentSize::Small)
                    .on_press_handler(TxHandler::from_erased(move |_, _| {
                        tog_store.update(&tog_scope, key, LoadingDemoState::default, |cur| {
                            cur.loading = !cur.loading;
                        });
                    }))
                    .build(cx),
                ),
        )
        .child(
            text("Focus the input after toggling Loading to see the localized spinner state.")
                .font(theme.font_extra_small())
                .color(theme.text_color_secondary)
                .wrap(),
        )
}

fn build_form(_s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let key = "doc-mention-form";
    let st = store.get_or_insert_with(&scope, key, FormDemoState::default);
    let field_w = 360.0_f32.min((theme.viewport_width - 120.0).max(200.0));

    let name_store = store.clone();
    let name_scope = scope.clone();
    let desc_store = store.clone();
    let desc_scope = scope.clone();
    let sub_store = store.clone();
    let sub_scope = scope.clone();
    let rst_store = store.clone();
    let rst_scope = scope.clone();

    let name_row = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(
            el().w(56.0).shrink_by(0.0).child(
                row()
                    .gap(4.0)
                    .center_y()
                    .child(text("*").font(theme.font_base()).color(theme.error.base))
                    .child(
                        text("name")
                            .font(theme.font_base())
                            .color(theme.text_color_regular),
                    ),
            ),
        )
        .child(
            col()
                .w(field_w)
                .gap(4.0)
                .child({
                    let mut m = Mention::new()
                        .key("doc-mention-form-name")
                        .value(st.name.clone())
                        .options(user_options())
                        .width(field_w)
                        .on_change_any(move |_, v, _| {
                            let val = v.to_owned();
                            name_store.update(&name_scope, key, FormDemoState::default, |cur| {
                                cur.name = val;
                                cur.name_err = None;
                                cur.submitted = false;
                            });
                        });
                    if st.name_err.is_some() {
                        m = m.status(ValidateStatus::Error);
                    }
                    m.build(cx)
                })
                .children(st.name_err.as_ref().map(|msg| {
                    text(msg.clone())
                        .font(theme.font_extra_small())
                        .color(theme.error.base)
                })),
        );

    let desc_row = row()
        .flex_wrap()
        .gap(12.0)
        .items_start()
        .child(
            el().w(56.0).pt(6.0).shrink_by(0.0).child(
                row()
                    .gap(4.0)
                    .center_y()
                    .child(text("*").font(theme.font_base()).color(theme.error.base))
                    .child(
                        text("desc")
                            .font(theme.font_base())
                            .color(theme.text_color_regular),
                    ),
            ),
        )
        .child(
            col()
                .w(field_w)
                .gap(4.0)
                .child({
                    let mut m = Mention::new()
                        .key("doc-mention-form-desc")
                        .mention_type(MentionType::Textarea)
                        .rows(3)
                        .value(st.desc.clone())
                        .options(user_options())
                        .width(field_w)
                        .on_change_any(move |_, v, _| {
                            let val = v.to_owned();
                            desc_store.update(&desc_scope, key, FormDemoState::default, |cur| {
                                cur.desc = val;
                                cur.desc_err = None;
                                cur.submitted = false;
                            });
                        });
                    if st.desc_err.is_some() {
                        m = m.status(ValidateStatus::Error);
                    }
                    m.build(cx)
                })
                .children(st.desc_err.as_ref().map(|msg| {
                    text(msg.clone())
                        .font(theme.font_extra_small())
                        .color(theme.error.base)
                })),
        );

    let mut actions = row()
        .flex_wrap()
        .gap(10.0)
        .pl(68.0)
        .center_y()
        .child(
            Button::new("Submit")
                .key("doc-mention-form-submit")
                .primary()
                .on_press_handler(TxHandler::from_erased(move |_, _| {
                    sub_store.update(&sub_scope, key, FormDemoState::default, |cur| {
                        let name_empty = cur.name.trim().is_empty();
                        let desc_empty = cur.desc.trim().is_empty();
                        cur.name_err = name_empty.then(|| String::from("Please input name"));
                        cur.desc_err = desc_empty.then(|| String::from("Please input desc"));
                        cur.submitted = !name_empty && !desc_empty;
                    });
                }))
                .build(cx),
        )
        .child(
            Button::new("Reset")
                .key("doc-mention-form-reset")
                .on_press_handler(TxHandler::from_erased(move |_, _| {
                    rst_store.update(&rst_scope, key, FormDemoState::default, |cur| {
                        *cur = FormDemoState::default();
                    });
                }))
                .build(cx),
        );
    if st.submitted {
        actions = actions.child(pill_badge(
            "Submitted",
            theme.success.light_9,
            theme.success.base,
            Some(theme.success.light_5),
            cx,
        ));
    }

    col()
        .w_full()
        .max_w(600.0)
        .gap(14.0)
        .child(name_row)
        .child(desc_row)
        .child(actions)
}

fn build_props(_s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let w = 320.0_f32.min((theme.viewport_width - 80.0).max(200.0));
    struct RawEntry {
        name: &'static str,
        id: &'static str,
        unable: bool,
    }
    let raw = [
        RawEntry {
            name: "Fuphoenixes",
            id: "Fuphoenixes",
            unable: true,
        },
        RawEntry {
            name: "kooriookami",
            id: "kooriookami",
            unable: false,
        },
        RawEntry {
            name: "Jeremy",
            id: "Jeremy",
            unable: true,
        },
        RawEntry {
            name: "btea",
            id: "btea",
            unable: false,
        },
    ];
    let opts: Vec<MentionOption> = raw
        .iter()
        .map(|entry| {
            MentionOption::with_label(entry.id, entry.name).disabled(entry.unable)
        })
        .collect();

    Mention::new()
        .key("doc-mention-props")
        .default_value("@")
        .options(opts)
        .width(w)
        .placeholder("Please input")
        .build(cx)
}

const MENTION_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "options",
        desc: "Mention suggestion option list",
        ty: "Vec<MentionOption>",
        default: "[]",
    },
    ApiRow {
        name: "prefix",
        desc: "Single-char prefix(es) triggering suggestions",
        ty: "Vec<String>",
        default: "[\"@\"]",
    },
    ApiRow {
        name: "split",
        desc: "Single-char delimiter inserted after selecting an option",
        ty: "String",
        default: "\" \"",
    },
    ApiRow {
        name: "mention_type",
        desc: "Single-line text input or multi-line textarea",
        ty: "MentionType",
        default: "Text",
    },
    ApiRow {
        name: "rows",
        desc: "Visible row count when in Textarea mode",
        ty: "usize",
        default: "3",
    },
    ApiRow {
        name: "whole",
        desc: "Delete completed mention token as a whole on Backspace",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "check_is_whole",
        desc: "Custom predicate checking whether a token is whole",
        ty: "Fn(&str, &str) -> bool",
        default: "None",
    },
    ApiRow {
        name: "filter_enabled",
        desc: "Toggle option filtering against the typed pattern",
        ty: "bool",
        default: "true",
    },
    ApiRow {
        name: "placement",
        desc: "Floating suggestion panel placement",
        ty: "Placement",
        default: "BottomStart",
    },
    ApiRow {
        name: "show_arrow",
        desc: "Render an aligned pointer arrow on the popper card",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "offset",
        desc: "Gap distance between input and popper card",
        ty: "f32",
        default: "4.0",
    },
    ApiRow {
        name: "loading",
        desc: "Show circular spinner and localized loading label",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "loading_text",
        desc: "Custom loading text (falls back to cx.locale().mention.loading)",
        ty: "Option<String>",
        default: "None",
    },
    ApiRow {
        name: "size",
        desc: "Input size (inherits FieldScope when omitted)",
        ty: "ComponentSize",
        default: "Default",
    },
    ApiRow {
        name: "variant",
        desc: "FieldChrome surface variant",
        ty: "Variant",
        default: "Outlined",
    },
    ApiRow {
        name: "clearable",
        desc: "Show FieldClearButton when non-empty (single-line)",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "disabled",
        desc: "Disable input and dropdown (inherits FieldScope)",
        ty: "Option<bool>",
        default: "None",
    },
    ApiRow {
        name: "label_renderer",
        desc: "Custom option row label renderer",
        ty: "Fn(&MentionOption, usize, &UiCtx) -> El",
        default: "None",
    },
];
