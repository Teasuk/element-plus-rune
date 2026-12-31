//! Interactive Element Plus `2.14.10` `Form` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/form/{basic-form,inline-form,alignment,size-control,validation,custom-validation,form-items,number-validate,accessibility}.vue`.
//! Uses only `Form`, `FormItem`, `Button`, `Alert`, and `FieldChrome` inputs so this page compiles
//! independently of unmerged sibling form widgets.

use element_plus_rune::basic::Button;
use element_plus_rune::feedback::alert::Alert;
use element_plus_rune::form::{
    Form, FormAsteriskPosition, FormItem, FormLabelPosition, FormRule, FormState,
};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{Cursor, El, Key, KeyEvent, KeyHandler, Tx, TxHandler, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const DEMO_MAX_WIDTH: f32 = 600.0;
const STATUS_KEY_PREFIX: &str = "ep-gallery/form/status/";
const UI_STATE_KEY: &str = "ep-gallery/form/ui-state";
const DOMAINS_KEY: &str = "ep-gallery/form/domains";

#[derive(Clone, Debug)]
struct FormDocUiState {
    align_form_pos: FormLabelPosition,
    align_item_pos: Option<FormLabelPosition>,
    size_value: ComponentSize,
    size_label_pos: FormLabelPosition,
    asterisk_pos: FormAsteriskPosition,
}

impl Default for FormDocUiState {
    fn default() -> Self {
        Self {
            align_form_pos: FormLabelPosition::Right,
            align_item_pos: None,
            size_value: ComponentSize::Default,
            size_label_pos: FormLabelPosition::Right,
            asterisk_pos: FormAsteriskPosition::Left,
        }
    }
}

#[derive(Clone, Debug)]
struct DynamicDomains {
    next_id: u64,
    items: Vec<u64>,
}

impl Default for DynamicDomains {
    fn default() -> Self {
        Self {
            next_id: 2,
            items: vec![1],
        }
    }
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "由输入框、选择器、单选框、多选框等控件组成，用以收集、校验、提交数据。完整对齐 Element Plus 2.14.10 的标签对齐、尺寸继承、行内布局与校验规则。"
    } else {
        "Collects, validates, and submits user data with Element Plus 2.14.10 label alignment, FieldScope size/disabled propagation, inline layout, dynamic items, and validation rules."
    };

    col()
        .key("ep-doc-form")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "form-demo-basic-form",
            if is_zh { "典型表单 (basic-form)" } else { "Basic form" },
            "Classic form with text inputs, zone selector chips, delivery toggle, activity type chips, resource chips, and action buttons.",
            build_basic_form(cx),
            cx,
        ))
        .child(demo_card(
            "form-demo-inline-form",
            if is_zh { "行内表单 (inline-form)" } else { "Inline form" },
            "When vertical space is constrained, set `inline(true)` to lay out form items horizontally with responsive wrapping.",
            build_inline_form(cx),
            cx,
        ))
        .child(demo_card(
            "form-demo-alignment",
            if is_zh { "对齐方式 (alignment)" } else { "Alignment" },
            "Switch `FormLabelPosition` (Left / Right / Top) at the form level and override per `FormItem`.",
            build_alignment(cx),
            cx,
        ))
        .child(demo_card(
            "form-demo-size-control",
            if is_zh { "尺寸控制 (size-control)" } else { "Size control" },
            "Toggle `ComponentSize` (`Large` / `Default` / `Small`) and watch `FieldScope` propagate to every inner field and button.",
            build_size_control(cx),
            cx,
        ))
        .child(demo_card(
            "form-demo-validation",
            if is_zh { "表单校验 (validation)" } else { "Validation" },
            "Built-in `Required`, `MinLen`, `MaxLen` rules with lazy `cx.locale().form.format_required`, `status_icon(true)`, Clear, and Reset.",
            build_validation(cx),
            cx,
        ))
        .child(demo_card(
            "form-demo-custom-validation",
            if is_zh { "自定义校验规则 (custom-validation)" } else { "Custom validation rules" },
            "Cross-field password confirmation using `FormRule::Custom` alongside numeric `FormRule::Range` validation for age.",
            build_custom_validation(cx),
            cx,
        ))
        .child(demo_card(
            "form-demo-form-items",
            if is_zh { "动态增减表单项 (form-items)" } else { "Delete or add form items dynamically" },
            "Email `Pattern` validation paired with dynamically added and removed required domain rows.",
            build_form_items(cx),
            cx,
        ))
        .child(demo_card(
            "form-demo-number-validate",
            if is_zh { "数字类型验证 (number-validate)" } else { "Number validate" },
            "Combine `Required`, numeric `Pattern`, and `Range` rules to validate numeric text input.",
            build_number_validate(cx),
            cx,
        ))
        .child(demo_card(
            "form-demo-accessibility",
            if is_zh { "无障碍 (accessibility)" } else { "Accessibility" },
            "Single labeled input and grouped multi-input field with explicit accessible labels on each child input.",
            build_accessibility(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Form 属性" } else { "Form Attributes" },
            FORM_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh { "FormItem 属性" } else { "FormItem Attributes" },
            FORM_ITEM_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic-form" => build_basic_form(cx),
        "inline-form" => build_inline_form(cx),
        "alignment" => build_alignment(cx),
        "size-control" => build_size_control(cx),
        "validation" => build_validation(cx),
        "custom-validation" => build_custom_validation(cx),
        "form-items" => build_form_items(cx),
        "number-validate" => build_number_validate(cx),
        "accessibility" => build_accessibility(cx),
        _ => return None,
    })
}

fn form_text_input(
    key: &str,
    form_key: &str,
    prop: &str,
    placeholder: &str,
    password: bool,
    width: Option<f32>,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let state = FormState::load(&store, &scope, form_key);
    let raw_val = state.value(prop).to_owned();
    let display_val = if password {
        "•".repeat(raw_val.chars().count())
    } else {
        raw_val.clone()
    };

    let size = cx.field_size().unwrap_or(theme.component_size);
    let disabled = cx.field_disabled();
    let status = cx.field_status();
    let focus_target = key.to_owned();
    let (fk_k, prop_k, st_k, sc_k) = (form_key.to_owned(), prop.to_owned(), store, scope);

    let text_el = if display_val.is_empty() {
        text(placeholder.to_owned())
            .w_full()
            .min_w(0.0)
            .truncate()
            .font(theme.size_font(size))
            .color(theme.text_color_placeholder)
    } else {
        text(display_val)
            .w_full()
            .min_w(0.0)
            .truncate()
            .font(theme.size_font(size))
            .color(if disabled {
                theme.disabled_text_color
            } else {
                theme.text_color_primary
            })
    };

    let mut inner = row()
        .key(key.to_owned())
        .role("textbox")
        .label(placeholder.to_owned())
        .w_full()
        .h_full()
        .center_y()
        .clip_x()
        .child(text_el);

    if !disabled {
        inner = inner
            .cursor(Cursor::Text)
            .focusable(true)
            .focus_on_press()
            .on_press(TxHandler::any(move |tx: &mut Tx| {
                tx.focus(&focus_target, false);
            }))
            .on_key_handler(KeyHandler::from_erased(move |_, ev: &KeyEvent, tx| {
                if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.logo {
                    return false;
                }
                match &ev.key {
                    Key::Text(t) => {
                        st_k.update_in_place(&sc_k, &fk_k, FormState::default, |fs| {
                            let mut next = fs.value(&prop_k).to_owned();
                            next.push_str(t);
                            fs.set_value(&prop_k, next);
                            fs.errors.remove(&prop_k);
                            fs.statuses.remove(&prop_k);
                        });
                        tx.instant();
                        true
                    }
                    Key::Backspace => {
                        st_k.update_in_place(&sc_k, &fk_k, FormState::default, |fs| {
                            let mut next = fs.value(&prop_k).to_owned();
                            next.pop();
                            fs.set_value(&prop_k, next);
                            fs.errors.remove(&prop_k);
                            fs.statuses.remove(&prop_k);
                        });
                        tx.instant();
                        true
                    }
                    _ => false,
                }
            }));
    }

    let mut chrome = FieldChrome::new(key)
        .variant(Variant::Outlined)
        .size(size)
        .status(status)
        .disabled(disabled);
    if let Some(w) = width {
        chrome = chrome.width(w);
    }
    chrome.shell(inner, cx)
}

fn single_choice_chips(
    key_prefix: &str,
    form_key: &str,
    prop: &str,
    options: &[(&str, &str)],
    cx: &UiCtx,
) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let current = FormState::load(&store, &scope, form_key)
        .value(prop)
        .to_owned();

    row()
        .flex_wrap()
        .gap(6.0)
        .center_y()
        .children(options.iter().map(|&(label, value)| {
            let active = current == value;
            let s = store.clone();
            let sc = scope.clone();
            let fk = form_key.to_owned();
            let p = prop.to_owned();
            let v = value.to_owned();
            let mut btn = Button::new(label)
                .key(format!("{key_prefix}-{value}"))
                .on_press_any(move |_| {
                    s.update_in_place(&sc, &fk, FormState::default, |fs| {
                        fs.set_value(&p, &v);
                        fs.errors.remove(&p);
                        fs.statuses.remove(&p);
                    });
                });
            if active {
                btn = btn.primary().plain(true);
            }
            btn.build(cx)
        }))
}

fn multi_choice_chips(
    key_prefix: &str,
    form_key: &str,
    prop: &str,
    options: &[&str],
    cx: &UiCtx,
) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let current = FormState::load(&store, &scope, form_key)
        .value(prop)
        .to_owned();
    let selected: Vec<&str> = current
        .split('|')
        .filter(|s| !s.is_empty())
        .collect();

    row()
        .flex_wrap()
        .gap(6.0)
        .center_y()
        .children(options.iter().map(|&opt| {
            let active = selected.contains(&opt);
            let s = store.clone();
            let sc = scope.clone();
            let fk = form_key.to_owned();
            let p = prop.to_owned();
            let v = opt.to_owned();
            let mut btn = Button::new(opt)
                .key(format!("{key_prefix}-{opt}"))
                .on_press_any(move |_| {
                    s.update_in_place(&sc, &fk, FormState::default, |fs| {
                        let mut parts: Vec<String> = fs
                            .value(&p)
                            .split('|')
                            .filter(|item| !item.is_empty())
                            .map(str::to_owned)
                            .collect();
                        if let Some(idx) = parts.iter().position(|item| item == &v) {
                            parts.remove(idx);
                        } else {
                            parts.push(v.clone());
                        }
                        fs.set_value(&p, parts.join("|"));
                        fs.errors.remove(&p);
                        fs.statuses.remove(&p);
                    });
                });
            if active {
                btn = btn.primary().plain(true);
            }
            btn.build(cx)
        }))
}

fn status_badge(form_id: &str, cx: &UiCtx) -> Option<El> {
    let theme = cx.theme();
    let key = format!("{STATUS_KEY_PREFIX}{form_id}");
    let (ok, msg) = cx.store().get::<(bool, String)>(cx.scope(), &key)?;
    let (bg, fg, border) = if ok {
        (theme.success.light_9, theme.success.base, theme.success.light_5)
    } else {
        (theme.danger.light_9, theme.danger.base, theme.danger.light_5)
    };
    Some(pill_badge(&msg, bg, fg, Some(border), cx))
}

fn set_status(store: &WidgetStore, scope: &str, form_id: &str, ok: bool, msg: impl Into<String>) {
    store.set(scope, &format!("{STATUS_KEY_PREFIX}{form_id}"), (ok, msg.into()));
}

fn build_basic_form(cx: &UiCtx) -> El {
    let fk = "ep-gallery/form/basic";
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let (s_submit, sc_submit) = (store.clone(), scope.clone());
    let (s_reset, sc_reset) = (store.clone(), scope.clone());

    let form_el = Form::new()
        .key(fk)
        .label_width_auto()
        .max_width(DEMO_MAX_WIDTH)
        .item(
            FormItem::labeled("Activity name")
                .key("bf-name")
                .prop("name")
                .child_fn(move |icx| {
                    form_text_input("bf-name-in", fk, "name", "Activity name", false, None, icx)
                }),
        )
        .item(
            FormItem::labeled("Activity zone")
                .key("bf-region")
                .prop("region")
                .child_fn(move |icx| {
                    single_choice_chips(
                        "bf-zone",
                        fk,
                        "region",
                        &[("Zone one", "shanghai"), ("Zone two", "beijing")],
                        icx,
                    )
                }),
        )
        .item(
            FormItem::labeled("Activity time")
                .key("bf-time")
                .children_fn(move |icx| {
                    vec![
                        form_text_input("bf-date-in", fk, "date1", "Pick a date", false, Some(150.0), icx),
                        text("-").color(icx.theme().text_color_secondary),
                        form_text_input("bf-time-in", fk, "date2", "Pick a time", false, Some(150.0), icx),
                    ]
                }),
        )
        .item(
            FormItem::labeled("Instant delivery")
                .key("bf-delivery")
                .prop("delivery")
                .child_fn(move |icx| {
                    single_choice_chips("bf-deliv", fk, "delivery", &[("Off", "off"), ("On", "on")], icx)
                }),
        )
        .item(
            FormItem::labeled("Activity type")
                .key("bf-type")
                .prop("type")
                .child_fn(move |icx| {
                    multi_choice_chips(
                        "bf-type-chip",
                        fk,
                        "type",
                        &[
                            "Online activities",
                            "Promotion activities",
                            "Offline activities",
                            "Simple brand exposure",
                        ],
                        icx,
                    )
                }),
        )
        .item(
            FormItem::labeled("Resources")
                .key("bf-resource")
                .prop("resource")
                .child_fn(move |icx| {
                    single_choice_chips(
                        "bf-res",
                        fk,
                        "resource",
                        &[("Sponsor", "sponsor"), ("Venue", "venue")],
                        icx,
                    )
                }),
        )
        .item(
            FormItem::labeled("Activity form")
                .key("bf-desc")
                .prop("desc")
                .child_fn(move |icx| {
                    form_text_input("bf-desc-in", fk, "desc", "Describe activity", false, None, icx)
                }),
        )
        .item(FormItem::new().key("bf-actions").children_fn(move |icx| {
            let s1 = s_submit.clone();
            let sc1 = sc_submit.clone();
            let s2 = s_reset.clone();
            let sc2 = sc_reset.clone();
            vec![
                Button::new("Create")
                    .key("bf-create")
                    .primary()
                    .on_press_any(move |_| {
                        let st = FormState::load(&s1, &sc1, fk);
                        set_status(
                            &s1,
                            &sc1,
                            "basic",
                            true,
                            format!("Submitted: {}", st.value("name")),
                        );
                    })
                    .build(icx),
                Button::new("Cancel")
                    .key("bf-cancel")
                    .on_press_any(move |_| {
                        FormState::reset_in_store(&s2, &sc2, fk);
                        let _ = s2.remove::<(bool, String)>(&sc2, &format!("{STATUS_KEY_PREFIX}basic"));
                    })
                    .build(icx),
            ]
        }))
        .build(cx);

    let mut wrap = col().w_full().gap(10.0).child(form_el);
    if let Some(badge) = status_badge("basic", cx) {
        wrap = wrap.child(badge);
    }
    wrap
}

fn build_inline_form(cx: &UiCtx) -> El {
    let fk = "ep-gallery/form/inline";
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();

    let form_el = Form::new()
        .key(fk)
        .inline(true)
        .item(
            FormItem::labeled("Approved by")
                .key("inf-user")
                .prop("user")
                .child_fn(move |icx| {
                    form_text_input("inf-user-in", fk, "user", "Approved by", false, Some(180.0), icx)
                }),
        )
        .item(
            FormItem::labeled("Activity zone")
                .key("inf-zone")
                .prop("region")
                .child_fn(move |icx| {
                    form_text_input("inf-zone-in", fk, "region", "Activity zone", false, Some(180.0), icx)
                }),
        )
        .item(
            FormItem::labeled("Activity time")
                .key("inf-date")
                .prop("date")
                .child_fn(move |icx| {
                    form_text_input("inf-date-in", fk, "date", "Pick a date", false, Some(160.0), icx)
                }),
        )
        .item(FormItem::new().key("inf-actions").child_fn(move |icx| {
            let s1 = store.clone();
            let sc1 = scope.clone();
            Button::new("Query")
                .key("inf-query")
                .primary()
                .on_press_any(move |_| {
                    let st = FormState::load(&s1, &sc1, fk);
                    set_status(
                        &s1,
                        &sc1,
                        "inline",
                        true,
                        format!("Query: user='{}' zone='{}'", st.value("user"), st.value("region")),
                    );
                })
                .build(icx)
        }))
        .build(cx);

    let mut wrap = col().w_full().gap(10.0).child(form_el);
    if let Some(badge) = status_badge("inline", cx) {
        wrap = wrap.child(badge);
    }
    wrap
}

fn build_alignment(cx: &UiCtx) -> El {
    let fk = "ep-gallery/form/alignment";
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let ui = store.get::<FormDocUiState>(&scope, UI_STATE_KEY).unwrap_or_default();
    let (s1, sc1) = (store.clone(), scope.clone());
    let (s2, sc2) = (store.clone(), scope.clone());

    let pos_choices = [
        ("Left", FormLabelPosition::Left),
        ("Right", FormLabelPosition::Right),
        ("Top", FormLabelPosition::Top),
    ];

    let mut name_item = FormItem::labeled("Name")
        .key("al-name")
        .prop("name")
        .child_fn(move |icx| form_text_input("al-name-in", fk, "name", "Name", false, None, icx));
    let mut zone_item = FormItem::labeled("Activity zone")
        .key("al-zone")
        .prop("region")
        .child_fn(move |icx| form_text_input("al-zone-in", fk, "region", "Activity zone", false, None, icx));
    let mut type_item = FormItem::labeled("Activity form")
        .key("al-type")
        .prop("type")
        .child_fn(move |icx| form_text_input("al-type-in", fk, "type", "Activity form", false, None, icx));
    if let Some(ip) = ui.align_item_pos {
        name_item = name_item.label_position(ip);
        zone_item = zone_item.label_position(ip);
        type_item = type_item.label_position(ip);
    }

    Form::new()
        .key(fk)
        .label_position(ui.align_form_pos)
        .label_width_auto()
        .max_width(DEMO_MAX_WIDTH)
        .item(
            FormItem::labeled("Form Align")
                .key("al-ctrl-form")
                .label_position(FormLabelPosition::Right)
                .child_fn(move |icx| {
                    row().flex_wrap().gap(6.0).children(pos_choices.iter().map(|&(lbl, p)| {
                        let s = s1.clone();
                        let sc = sc1.clone();
                        let mut b = Button::new(lbl)
                            .key(format!("al-fp-{}", p.as_str()))
                            .on_press_any(move |_| {
                                s.update_in_place(&sc, UI_STATE_KEY, FormDocUiState::default, |u| {
                                    u.align_form_pos = p;
                                });
                            });
                        if ui.align_form_pos == p {
                            b = b.primary().plain(true);
                        }
                        b.build(icx)
                    }))
                }),
        )
        .item(
            FormItem::labeled("Form Item Align")
                .key("al-ctrl-item")
                .label_position(FormLabelPosition::Right)
                .child_fn(move |icx| {
                    let choices = [
                        ("Empty", None),
                        ("Left", Some(FormLabelPosition::Left)),
                        ("Right", Some(FormLabelPosition::Right)),
                        ("Top", Some(FormLabelPosition::Top)),
                    ];
                    row().flex_wrap().gap(6.0).children(choices.iter().map(|&(lbl, p)| {
                        let s = s2.clone();
                        let sc = sc2.clone();
                        let k = p.map(FormLabelPosition::as_str).unwrap_or("empty");
                        let mut b = Button::new(lbl)
                            .key(format!("al-ip-{k}"))
                            .on_press_any(move |_| {
                                s.update_in_place(&sc, UI_STATE_KEY, FormDocUiState::default, |u| {
                                    u.align_item_pos = p;
                                });
                            });
                        if ui.align_item_pos == p {
                            b = b.primary().plain(true);
                        }
                        b.build(icx)
                    }))
                }),
        )
        .item(name_item)
        .item(zone_item)
        .item(type_item)
        .build(cx)
}

fn build_size_control(cx: &UiCtx) -> El {
    let fk = "ep-gallery/form/size";
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let ui = store.get::<FormDocUiState>(&scope, UI_STATE_KEY).unwrap_or_default();

    let sizes = [
        ("large", ComponentSize::Large),
        ("default", ComponentSize::Default),
        ("small", ComponentSize::Small),
    ];
    let positions = [
        ("Left", FormLabelPosition::Left),
        ("Right", FormLabelPosition::Right),
        ("Top", FormLabelPosition::Top),
    ];

    let controls = row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(row().gap(4.0).children(sizes.iter().map(|&(lbl, sz)| {
            let s = store.clone();
            let sc = scope.clone();
            let mut b = Button::new(lbl)
                .key(format!("sz-btn-{}", sz.as_str()))
                .size(ComponentSize::Small)
                .on_press_any(move |_| {
                    s.update_in_place(&sc, UI_STATE_KEY, FormDocUiState::default, |u| {
                        u.size_value = sz;
                    });
                });
            if ui.size_value == sz {
                b = b.primary().plain(true);
            }
            b.build(cx)
        })))
        .child(row().gap(4.0).children(positions.iter().map(|&(lbl, p)| {
            let s = store.clone();
            let sc = scope.clone();
            let mut b = Button::new(lbl)
                .key(format!("sz-pos-{}", p.as_str()))
                .size(ComponentSize::Small)
                .on_press_any(move |_| {
                    s.update_in_place(&sc, UI_STATE_KEY, FormDocUiState::default, |u| {
                        u.size_label_pos = p;
                    });
                });
            if ui.size_label_pos == p {
                b = b.primary().plain(true);
            }
            b.build(cx)
        })));

    let form_el = Form::new()
        .key(fk)
        .size(ui.size_value)
        .label_position(ui.size_label_pos)
        .label_width_auto()
        .max_width(DEMO_MAX_WIDTH)
        .item(
            FormItem::labeled("Activity name")
                .key("sz-name")
                .prop("name")
                .child_fn(move |icx| {
                    form_text_input("sz-name-in", fk, "name", "Activity name", false, None, icx)
                }),
        )
        .item(
            FormItem::labeled("Activity zone")
                .key("sz-zone")
                .prop("region")
                .child_fn(move |icx| {
                    single_choice_chips(
                        "sz-z",
                        fk,
                        "region",
                        &[("Zone one", "shanghai"), ("Zone two", "beijing")],
                        icx,
                    )
                }),
        )
        .item(
            FormItem::labeled("Resources")
                .key("sz-res")
                .prop("resource")
                .child_fn(move |icx| {
                    single_choice_chips(
                        "sz-r",
                        fk,
                        "resource",
                        &[("Sponsor", "sponsor"), ("Venue", "venue")],
                        icx,
                    )
                }),
        )
        .item(FormItem::new().key("sz-actions").children_fn(|icx| {
            vec![
                Button::new("Create").key("sz-create").primary().build(icx),
                Button::new("Cancel").key("sz-cancel").build(icx),
            ]
        }))
        .build(cx);

    col().w_full().gap(16.0).child(controls).child(form_el)
}

fn build_validation(cx: &UiCtx) -> El {
    let fk = "ep-gallery/form/validation";
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let loc = cx.locale().form.clone();
    let ui = store.get::<FormDocUiState>(&scope, UI_STATE_KEY).unwrap_or_default();

    let (s_sub, sc_sub, l_sub) = (store.clone(), scope.clone(), loc);
    let (s_clr, sc_clr) = (store.clone(), scope.clone());
    let (s_rst, sc_rst) = (store.clone(), scope.clone());
    let (s_ast, sc_ast) = (store.clone(), scope.clone());

    let ast_bar = row().flex_wrap().gap(8.0).center_y().child(
        Button::new(format!("Asterisk: {}", ui.asterisk_pos.as_str()))
            .key("val-ast-toggle")
            .size(ComponentSize::Small)
            .on_press_any(move |_| {
                s_ast.update_in_place(&sc_ast, UI_STATE_KEY, FormDocUiState::default, |u| {
                    u.asterisk_pos = match u.asterisk_pos {
                        FormAsteriskPosition::Left => FormAsteriskPosition::Right,
                        FormAsteriskPosition::Right => FormAsteriskPosition::Left,
                    };
                });
            })
            .build(cx),
    );

    let form_el = Form::new()
        .key(fk)
        .label_width_auto()
        .max_width(DEMO_MAX_WIDTH)
        .status_icon(true)
        .require_asterisk_position(ui.asterisk_pos)
        .item(
            FormItem::labeled("Activity name")
                .key("val-name")
                .prop("name")
                .initial_value("Hello")
                .rules(vec![
                    FormRule::required(),
                    FormRule::min_len_msg(3, "Length should be 3 to 5"),
                    FormRule::max_len_msg(5, "Length should be 3 to 5"),
                ])
                .child_fn(move |icx| {
                    form_text_input("val-name-in", fk, "name", "Type 3-5 chars", false, None, icx)
                }),
        )
        .item(
            FormItem::labeled("Activity zone")
                .key("val-zone")
                .prop("region")
                .rule(FormRule::required_msg("Please select Activity zone"))
                .child_fn(move |icx| {
                    single_choice_chips(
                        "val-z",
                        fk,
                        "region",
                        &[("Zone one", "shanghai"), ("Zone two", "beijing")],
                        icx,
                    )
                }),
        )
        .item(
            FormItem::labeled("Activity form")
                .key("val-desc")
                .prop("desc")
                .rule(FormRule::required())
                .child_fn(move |icx| {
                    form_text_input("val-desc-in", fk, "desc", "Describe activity", false, None, icx)
                }),
        )
        .item(FormItem::new().key("val-actions").children_fn(move |icx| {
            let (s1, sc1, l1) = (s_sub.clone(), sc_sub.clone(), l_sub.clone());
            let (s2, sc2) = (s_clr.clone(), sc_clr.clone());
            let (s3, sc3) = (s_rst.clone(), sc_rst.clone());
            vec![
                Button::new("Create")
                    .key("val-submit")
                    .primary()
                    .on_press_any(move |_| {
                        let ok = FormState::validate_in_store(&s1, &sc1, fk, &l1);
                        set_status(
                            &s1,
                            &sc1,
                            "validation",
                            ok,
                            if ok { "Validation passed!" } else { "Please fix highlighted fields" },
                        );
                    })
                    .build(icx),
                Button::new("Clear")
                    .key("val-clear")
                    .on_press_any(move |_| {
                        FormState::clear_validate_in_store(&s2, &sc2, fk, &[]);
                        let _ = s2.remove::<(bool, String)>(&sc2, &format!("{STATUS_KEY_PREFIX}validation"));
                    })
                    .build(icx),
                Button::new("Reset")
                    .key("val-reset")
                    .on_press_any(move |_| {
                        FormState::reset_in_store(&s3, &sc3, fk);
                        let _ = s3.remove::<(bool, String)>(&sc3, &format!("{STATUS_KEY_PREFIX}validation"));
                    })
                    .build(icx),
            ]
        }))
        .build(cx);

    let mut wrap = col().w_full().gap(12.0).child(ast_bar).child(form_el);
    if let Some(badge) = status_badge("validation", cx) {
        wrap = wrap.child(badge);
    }
    wrap
}

fn build_custom_validation(cx: &UiCtx) -> El {
    let fk = "ep-gallery/form/custom-validation";
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let loc = cx.locale().form.clone();
    let current_pass = FormState::load(&store, &scope, fk).value("pass").to_owned();
    let (s_sub, sc_sub, l_sub) = (store.clone(), scope.clone(), loc);
    let (s_rst, sc_rst) = (store.clone(), scope.clone());

    let form_el = Form::new()
        .key(fk)
        .label_width_auto()
        .max_width(DEMO_MAX_WIDTH)
        .status_icon(true)
        .item(
            FormItem::labeled("Password")
                .key("cv-pass")
                .prop("pass")
                .rule(FormRule::required_msg("Please input the password"))
                .child_fn(move |icx| {
                    form_text_input("cv-pass-in", fk, "pass", "Enter password", true, None, icx)
                }),
        )
        .item(
            FormItem::labeled("Confirm")
                .key("cv-check")
                .prop("checkPass")
                .rules(vec![
                    FormRule::required_msg("Please input the password again"),
                    FormRule::custom(move |v| {
                        if v == current_pass {
                            Ok(())
                        } else {
                            Err(String::from("Two inputs don't match!"))
                        }
                    }),
                ])
                .child_fn(move |icx| {
                    form_text_input("cv-check-in", fk, "checkPass", "Repeat password", true, None, icx)
                }),
        )
        .item(
            FormItem::labeled("Age")
                .key("cv-age")
                .prop("age")
                .rules(vec![
                    FormRule::required_msg("Please input the age"),
                    FormRule::range_msg(18.0, 120.0, "Age must be between 18 and 120"),
                ])
                .child_fn(move |icx| {
                    form_text_input("cv-age-in", fk, "age", "18 - 120", false, None, icx)
                }),
        )
        .item(FormItem::new().key("cv-actions").children_fn(move |icx| {
            let (s1, sc1, l1) = (s_sub.clone(), sc_sub.clone(), l_sub.clone());
            let (s2, sc2) = (s_rst.clone(), sc_rst.clone());
            vec![
                Button::new("Submit")
                    .key("cv-submit")
                    .primary()
                    .on_press_any(move |_| {
                        let ok = FormState::validate_in_store(&s1, &sc1, fk, &l1);
                        set_status(
                            &s1,
                            &sc1,
                            "custom-validation",
                            ok,
                            if ok { "All custom rules passed" } else { "Check password/age rules" },
                        );
                    })
                    .build(icx),
                Button::new("Reset")
                    .key("cv-reset")
                    .on_press_any(move |_| {
                        FormState::reset_in_store(&s2, &sc2, fk);
                        let _ = s2.remove::<(bool, String)>(
                            &sc2,
                            &format!("{STATUS_KEY_PREFIX}custom-validation"),
                        );
                    })
                    .build(icx),
            ]
        }))
        .build(cx);

    let mut wrap = col().w_full().gap(10.0).child(form_el);
    if let Some(badge) = status_badge("custom-validation", cx) {
        wrap = wrap.child(badge);
    }
    wrap
}

fn build_form_items(cx: &UiCtx) -> El {
    let fk = "ep-gallery/form/dynamic-items";
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let loc = cx.locale().form.clone();
    let domains = store.get::<DynamicDomains>(&scope, DOMAINS_KEY).unwrap_or_default();

    let mut form = Form::new()
        .key(fk)
        .label_width_auto()
        .max_width(DEMO_MAX_WIDTH)
        .item(
            FormItem::labeled("Email")
                .key("fi-email")
                .prop("email")
                .rules(vec![
                    FormRule::required_msg("Please input email address"),
                    FormRule::pattern_msg(
                        r"^[^@\s]+@[^@\s]+\.[^@\s]+$",
                        "Please input correct email address",
                    ),
                ])
                .child_fn(move |icx| {
                    form_text_input("fi-email-in", fk, "email", "name@example.com", false, None, icx)
                }),
        );

    for (idx, &dom_id) in domains.items.iter().enumerate() {
        let prop = format!("domain_{dom_id}");
        let s_del = store.clone();
        let sc_del = scope.clone();
        let prop_del = prop.clone();
        form = form.item(
            FormItem::labeled(format!("Domain{idx}"))
                .key(format!("fi-dom-{dom_id}"))
                .prop(prop.clone())
                .rule(FormRule::required_msg("domain can not be null"))
                .children_fn(move |icx| {
                    let s = s_del.clone();
                    let sc = sc_del.clone();
                    let pd = prop_del.clone();
                    vec![
                        form_text_input(
                            &format!("fi-dom-in-{dom_id}"),
                            fk,
                            &prop_del,
                            "example.com",
                            false,
                            None,
                            icx,
                        )
                        .grow(1.0)
                        .min_w(0.0),
                        Button::new("Delete")
                            .key(format!("fi-dom-del-{dom_id}"))
                            .icon(&icons::DELETE)
                            .on_press_any(move |_| {
                                s.update_in_place(&sc, DOMAINS_KEY, DynamicDomains::default, |d| {
                                    d.items.retain(|&x| x != dom_id);
                                });
                                s.update_in_place(&sc, fk, FormState::default, |fs| {
                                    fs.rules.remove(&pd);
                                    fs.errors.remove(&pd);
                                    fs.statuses.remove(&pd);
                                });
                            })
                            .build(icx),
                    ]
                }),
        );
    }

    let (s_sub, sc_sub, l_sub) = (store.clone(), scope.clone(), loc);
    let (s_add, sc_add) = (store.clone(), scope.clone());
    let (s_rst, sc_rst) = (store.clone(), scope.clone());
    let form_el = form
        .item(FormItem::new().key("fi-actions").children_fn(move |icx| {
            let (s1, sc1, l1) = (s_sub.clone(), sc_sub.clone(), l_sub.clone());
            let (s2, sc2) = (s_add.clone(), sc_add.clone());
            let (s3, sc3) = (s_rst.clone(), sc_rst.clone());
            vec![
                Button::new("Submit")
                    .key("fi-submit")
                    .primary()
                    .on_press_any(move |_| {
                        let ok = FormState::validate_in_store(&s1, &sc1, fk, &l1);
                        set_status(
                            &s1,
                            &sc1,
                            "form-items",
                            ok,
                            if ok { "Submitted dynamic form" } else { "Missing email or domain" },
                        );
                    })
                    .build(icx),
                Button::new("New domain")
                    .key("fi-add")
                    .icon(&icons::PLUS)
                    .on_press_any(move |_| {
                        s2.update_in_place(&sc2, DOMAINS_KEY, DynamicDomains::default, |d| {
                            let id = d.next_id;
                            d.next_id += 1;
                            d.items.push(id);
                        });
                    })
                    .build(icx),
                Button::new("Reset")
                    .key("fi-reset")
                    .icon(&icons::REFRESH)
                    .on_press_any(move |_| {
                        FormState::reset_in_store(&s3, &sc3, fk);
                        let _ = s3.remove::<(bool, String)>(&sc3, &format!("{STATUS_KEY_PREFIX}form-items"));
                    })
                    .build(icx),
            ]
        }))
        .build(cx);

    let mut wrap = col().w_full().gap(10.0).child(form_el);
    if let Some(badge) = status_badge("form-items", cx) {
        wrap = wrap.child(badge);
    }
    wrap
}

fn build_number_validate(cx: &UiCtx) -> El {
    let fk = "ep-gallery/form/number";
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let loc = cx.locale().form.clone();
    let (s_sub, sc_sub, l_sub) = (store.clone(), scope.clone(), loc);
    let (s_rst, sc_rst) = (store.clone(), scope.clone());

    let form_el = Form::new()
        .key(fk)
        .label_width_auto()
        .max_width(DEMO_MAX_WIDTH)
        .item(
            FormItem::labeled("age")
                .key("nv-age")
                .prop("age")
                .rules(vec![
                    FormRule::required_msg("age is required"),
                    FormRule::pattern_msg(r"^-?\d+(\.\d+)?$", "age must be a number"),
                    FormRule::range_msg(0.0, 150.0, "age must be between 0 and 150"),
                ])
                .child_fn(move |icx| {
                    form_text_input("nv-age-in", fk, "age", "Enter number", false, None, icx)
                }),
        )
        .item(FormItem::new().key("nv-actions").children_fn(move |icx| {
            let (s1, sc1, l1) = (s_sub.clone(), sc_sub.clone(), l_sub.clone());
            let (s2, sc2) = (s_rst.clone(), sc_rst.clone());
            vec![
                Button::new("Submit")
                    .key("nv-submit")
                    .primary()
                    .on_press_any(move |_| {
                        let ok = FormState::validate_in_store(&s1, &sc1, fk, &l1);
                        set_status(
                            &s1,
                            &sc1,
                            "number-validate",
                            ok,
                            if ok { "Valid numeric age" } else { "Age must be a valid number" },
                        );
                    })
                    .build(icx),
                Button::new("Reset")
                    .key("nv-reset")
                    .on_press_any(move |_| {
                        FormState::reset_in_store(&s2, &sc2, fk);
                        let _ = s2.remove::<(bool, String)>(
                            &sc2,
                            &format!("{STATUS_KEY_PREFIX}number-validate"),
                        );
                    })
                    .build(icx),
            ]
        }))
        .build(cx);

    let mut wrap = col().w_full().gap(10.0).child(form_el);
    if let Some(badge) = status_badge("number-validate", cx) {
        wrap = wrap.child(badge);
    }
    wrap
}

fn build_accessibility(cx: &UiCtx) -> El {
    let fk = "ep-gallery/form/a11y";
    Form::new()
        .key(fk)
        .label_position(FormLabelPosition::Left)
        .label_width_auto()
        .max_width(DEMO_MAX_WIDTH)
        .child(
            el().w_full().pb(12.0).child(
                Alert::new("\"Full Name\" label is attached to the single input below:")
                    .key("a11y-alert-1")
                    .info()
                    .show_icon(true)
                    .closable(false)
                    .build(cx),
            ),
        )
        .item(
            FormItem::labeled("Full Name")
                .key("a11y-full")
                .prop("fullName")
                .child_fn(move |icx| {
                    form_text_input("a11y-full-in", fk, "fullName", "Full Name", false, None, icx)
                }),
        )
        .child(
            el().w_full().pb(12.0).child(
                Alert::new("\"Your Information\" labels the group; each child input defines its own accessible label.")
                    .key("a11y-alert-2")
                    .info()
                    .show_icon(true)
                    .closable(false)
                    .build(cx),
            ),
        )
        .item(
            FormItem::labeled("Your Information")
                .key("a11y-group")
                .group(true)
                .children_fn(move |icx| {
                    vec![
                        form_text_input("a11y-first-in", fk, "firstName", "First Name", false, None, icx)
                            .grow(1.0)
                            .min_w(120.0),
                        form_text_input("a11y-last-in", fk, "lastName", "Last Name", false, None, icx)
                            .grow(1.0)
                            .min_w(120.0),
                    ]
                }),
        )
        .build(cx)
}

const FORM_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "key", desc: "Element key and WidgetStore key for FormState", ty: "impl Into<String>", default: "\"ep-form\"" },
    ApiRow { name: "label_position", desc: "Alignment of item labels (Left, Right, Top)", ty: "FormLabelPosition", default: "Right" },
    ApiRow { name: "label_width", desc: "Fixed label width in pixels (or label_width_auto())", ty: "f32", default: "Auto" },
    ApiRow { name: "label_suffix", desc: "Suffix appended to every item label", ty: "impl Into<String>", default: "\"\"" },
    ApiRow { name: "inline", desc: "Lay out form items inline with wrapping", ty: "bool", default: "false" },
    ApiRow { name: "inline_message", desc: "Render validation errors inline beside controls", ty: "bool", default: "false" },
    ApiRow { name: "show_message", desc: "Show validation error messages", ty: "bool", default: "true" },
    ApiRow { name: "status_icon", desc: "Display validation status icon beside controls", ty: "bool", default: "false" },
    ApiRow { name: "hide_required_asterisk", desc: "Hide required red asterisk beside labels", ty: "bool", default: "false" },
    ApiRow { name: "require_asterisk_position", desc: "Place asterisk before or after label text", ty: "FormAsteriskPosition", default: "Left" },
    ApiRow { name: "size", desc: "Propagated ComponentSize via FieldScope", ty: "ComponentSize", default: "theme default" },
    ApiRow { name: "disabled", desc: "Disable all inner controls via FieldScope", ty: "bool", default: "false" },
    ApiRow { name: "rules", desc: "Validation rules map keyed by prop", ty: "BTreeMap<String, Vec<FormRule>>", default: "empty" },
];

const FORM_ITEM_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "label", desc: "Field label text", ty: "impl Into<String>", default: "None" },
    ApiRow { name: "prop", desc: "FormState field key for validation and reset", ty: "impl Into<String>", default: "None" },
    ApiRow { name: "label_position", desc: "Per-item override of label alignment", ty: "FormLabelPosition", default: "inherited" },
    ApiRow { name: "label_width", desc: "Per-item override of label width in px", ty: "f32", default: "inherited" },
    ApiRow { name: "required", desc: "Explicit required asterisk toggle", ty: "bool", default: "from rules" },
    ApiRow { name: "rules / rule", desc: "Item-level FormRule validators", ty: "Vec<FormRule>", default: "empty" },
    ApiRow { name: "initial_value", desc: "Initial snapshot value for reset", ty: "impl Into<String>", default: "\"\"" },
    ApiRow { name: "error", desc: "Explicit error message override", ty: "impl Into<String>", default: "None" },
    ApiRow { name: "validate_status", desc: "Explicit ValidateStatus override", ty: "ValidateStatus", default: "None" },
    ApiRow { name: "inline_message", desc: "Per-item inline error override", ty: "bool", default: "inherited" },
    ApiRow { name: "show_message", desc: "Per-item error visibility override", ty: "bool", default: "inherited" },
    ApiRow { name: "status_icon", desc: "Per-item status icon override", ty: "bool", default: "inherited" },
    ApiRow { name: "size / disabled", desc: "Per-item FieldScope overrides", ty: "ComponentSize / bool", default: "inherited" },
    ApiRow { name: "child_fn / children_fn", desc: "Lazy child builder receiving derived &UiCtx", ty: "FnOnce(&UiCtx) -> El", default: "—" },
];
