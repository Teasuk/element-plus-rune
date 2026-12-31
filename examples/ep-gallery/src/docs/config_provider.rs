//! Interactive Element Plus `2.14.10` `ConfigProvider` documentation page.
//!
//! Mirrors all official `.ref/element-plus/docs/examples/config-provider/` demos
//! (`usage`, `button`, `card`, `dialog`, `empty-values`, `link`, `message`, `table`)
//! plus live nested Dark/Light, `en-US`/`zh-CN`, `ComponentSize`, and `DensityProfile::IdeDense` demos.

use element_plus_rune::basic::{Button, ButtonType, Link};
use element_plus_rune::configuration::ConfigProvider as ConfigProviderWidget;
use element_plus_rune::data::{Card, Table, TableColumn};
use element_plus_rune::feedback::{
    Dialog, MessageController, MessageItem, MessagePlacement,
};
use element_plus_rune::form::{
    Checkbox, RadioGroup, RadioOption, Select, SelectOption, Switch,
};
use element_plus_rune::locale::ElLocale;
use element_plus_rune::others::Divider;
use element_plus_rune::prelude::*;
use element_plus_rune::theme::{
    CardConfig, CardShadowConfig, DensityProfile, DialogConfig, LinkConfig, LinkTypeConfig,
    LinkUnderlineConfig, MessageConfig, TableConfig,
};
use rune::{El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::{GalleryState, PrimaryPreset};

pub fn render(route: &RouteMeta, s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "通过 ConfigProvider 为任意子树独立覆盖明暗主题、主色种子、语言包、组件尺寸与高密度布局。"
    } else {
        "Override dark/light mode, primary seed color, locale pack, component size, and density profile for any nested subtree without mutating the parent context."
    };

    col()
        .key("ep-doc-config-provider")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "cfg-demo-usage",
            if is_zh { "子树国际化 (usage)" } else { "Scoped Locale" },
            "Switch between `zh-CN` and `en-US` inside a nested `ConfigProvider` while parent chrome stays unchanged.",
            build_usage(s, cx),
            cx,
        ))
        .child(demo_card(
            "cfg-demo-theme",
            if is_zh { "嵌套明暗与主色" } else { "Nested Theme & Primary Seed" },
            "Toggle Dark/Light mode and seed color exclusively for the inner preview card.",
            build_theme(s, cx),
            cx,
        ))
        .child(demo_card(
            "cfg-demo-size-density",
            if is_zh { "尺寸与桌面密度" } else { "Size & DensityProfile" },
            "Compare `Large (40px)` / `Default (32px)` / `Small (24px)` and `Standard` / `Compact` / `DesktopCompact` / `IdeDense (24px)`.",
            build_size_density(s, cx),
            cx,
        ))
        .child(demo_card(
            "cfg-demo-button-config",
            if is_zh { "按钮配置 (button)" } else { "Scoped Button Config" },
            "Interactive toggles mirroring Element Plus `config-provider/button.vue`.",
            build_button_config(s, cx),
            cx,
        ))
        .child(demo_card(
            "cfg-demo-card",
            if is_zh { "卡片配置 (card)" } else { "Card Config" },
            "Globally configure `Card` shadow policy (`always` / `hover` / `never`).",
            build_card_config(cx),
            cx,
        ))
        .child(demo_card(
            "cfg-demo-dialog",
            if is_zh { "对话框配置 (dialog)" } else { "Dialog Config" },
            "Globally configure `Dialog` `alignCenter`, `draggable`, `overflow`, and `transition`.",
            build_dialog_config(cx),
            cx,
        ))
        .child(demo_card(
            "cfg-demo-empty-values",
            if is_zh { "空值配置 (empty-values)" } else { "Empty Values Config" },
            "Configure `emptyValues` and `valueOnClear` for clearable form controls.",
            build_empty_values_config(cx),
            cx,
        ))
        .child(demo_card(
            "cfg-demo-link",
            if is_zh { "链接配置 (link)" } else { "Link Config" },
            "Globally configure `Link` semantic `type` and `underline` visibility mode.",
            build_link_config(cx),
            cx,
        ))
        .child(demo_card(
            "cfg-demo-message",
            if is_zh { "消息配置 (message)" } else { "Message Config" },
            "Globally configure `Message` `max`, `plain`, `grouping`, and `show_close`.",
            build_message_config(cx),
            cx,
        ))
        .child(demo_card(
            "cfg-demo-table",
            if is_zh { "表格配置 (table)" } else { "Table Config" },
            "Globally configure `Table` `showOverflowTooltip` while allowing explicit per-column overrides.",
            build_table_config(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "ConfigProvider 属性" } else { "ConfigProvider Attributes" },
            CONFIG_PROVIDER_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "usage" => build_usage(s, cx),
        "theme" => build_theme(s, cx),
        "size-density" => build_size_density(s, cx),
        "button-config" => build_button_config(s, cx),
        "card" => build_card_config(cx),
        "dialog" => build_dialog_config(cx),
        "empty-values" => build_empty_values_config(cx),
        "link" => build_link_config(cx),
        "message" => build_message_config(cx),
        "table" => build_table_config(cx),
        _ => return None,
    })
}

fn build_usage(s: &GalleryState, cx: &UiCtx) -> El {
    let scoped_locale = if s.cfg_zh {
        ElLocale::zh_cn()
    } else {
        ElLocale::en_us()
    };
    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new("Switch Language")
                        .key("cfg-switch-lang")
                        .primary()
                        .on_press(|st: &mut GalleryState| st.cfg_zh = !st.cfg_zh)
                        .build(cx),
                )
                .child(pill_badge(
                    &format!("Parent: {}", cx.locale().lang_tag()),
                    cx.theme().fill_color_light,
                    cx.theme().text_color_regular,
                    Some(cx.theme().border_color_lighter),
                    cx,
                )),
        )
        .child(
            ConfigProviderWidget::new()
                .locale(scoped_locale)
                .child(|scx| {
                    let t = scx.theme();
                    let loc = scx.locale();
                    col()
                        .w_full()
                        .padding(16.0)
                        .gap(10.0)
                        .radius(t.border_radius_base)
                        .fill(t.fill_color_light)
                        .border(1.0, t.border_color_lighter)
                        .child(
                            row()
                                .flex_wrap()
                                .gap(8.0)
                                .center_y()
                                .child(pill_badge(
                                    &format!("Scoped: {}", loc.lang_tag()),
                                    t.primary.light_9,
                                    t.primary.base,
                                    Some(t.primary.light_5),
                                    scx,
                                ))
                                .child(
                                    text(format!("first_day_of_week = {}", loc.datepicker.first_day_of_week))
                                        .font(t.font_tabular(t.font_size_small))
                                        .color(t.text_color_secondary),
                                ),
                        )
                        .child(
                            row()
                                .flex_wrap()
                                .gap(16.0)
                                .child(
                                    text(format!("Empty: {}", loc.table.empty_text))
                                        .font(t.font_sm())
                                        .color(t.text_color_primary)
                                        .selectable(true),
                                )
                                .child(
                                    text(format!("Confirm: {}", loc.messagebox.confirm))
                                        .font(t.font_sm())
                                        .color(t.text_color_primary)
                                        .selectable(true),
                                )
                                .child(
                                    text(format!("Cancel: {}", loc.messagebox.cancel))
                                        .font(t.font_sm())
                                        .color(t.text_color_primary)
                                        .selectable(true),
                                )
                                .child(
                                    text(format!("Pagination: {}", loc.pagination.format_total(100)))
                                        .font(t.font_sm())
                                        .color(t.text_color_primary)
                                        .selectable(true),
                                ),
                        )
                        .child(
                            row()
                                .flex_wrap()
                                .gap(8.0)
                                .child(Button::new(loc.messagebox.confirm.clone()).key("cfg-loc-ok").primary().build(scx))
                                .child(Button::new(loc.messagebox.cancel.clone()).key("cfg-loc-cancel").build(scx)),
                        )
                })
                .build(cx),
        )
}

fn build_theme(s: &GalleryState, cx: &UiCtx) -> El {
    let dark = s.cfg_nested_dark;
    let primary = s.cfg_primary;
    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new(if dark { "Scoped: Dark" } else { "Scoped: Light" })
                        .key("cfg-theme-toggle")
                        .icon(if dark {
                            &element_plus_rune::icons::MOON
                        } else {
                            &element_plus_rune::icons::SUNNY
                        })
                        .on_press(|st: &mut GalleryState| st.cfg_nested_dark = !st.cfg_nested_dark)
                        .build(cx),
                )
                .children(PrimaryPreset::ALL.into_iter().map(|preset| {
                    let active = primary == preset;
                    Button::new(preset.short_hex())
                        .key(format!("cfg-seed-{}", preset.short_hex()))
                        .size(ComponentSize::Small)
                        .color(preset.color())
                        .plain(!active)
                        .on_press(move |st: &mut GalleryState| st.cfg_primary = preset)
                        .build(cx)
                })),
        )
        .child(
            ConfigProviderWidget::new()
                .dark(dark)
                .primary(primary.color())
                .child(move |scx| {
                    let t = scx.theme();
                    col()
                        .w_full()
                        .padding(18.0)
                        .gap(12.0)
                        .radius(t.border_radius_base)
                        .fill(t.bg_color)
                        .border(1.0, t.border_color)
                        .child(
                            row()
                                .flex_wrap()
                                .gap(10.0)
                                .center_y()
                                .child(
                                    text(if t.dark {
                                        "Nested Dark Surface (#141414)"
                                    } else {
                                        "Nested Light Surface (#FFFFFF)"
                                    })
                                    .font(t.font_strong())
                                    .color(t.text_color_primary),
                                )
                                .child(pill_badge(
                                    &element_plus_rune::to_hex(t.primary.base),
                                    t.primary.light_9,
                                    t.primary.base,
                                    Some(t.primary.light_5),
                                    scx,
                                )),
                        )
                        .child(
                            row()
                                .flex_wrap()
                                .gap(10.0)
                                .child(Button::new("Primary").key("cfg-inner-pri").primary().build(scx))
                                .child(Button::new("Plain").key("cfg-inner-plain").primary().plain(true).build(scx))
                                .child(Button::new("Default").key("cfg-inner-def").build(scx))
                                .child(Button::new("Disabled").key("cfg-inner-dis").primary().disabled(true).build(scx)),
                        )
                })
                .build(cx),
        )
}

fn build_size_density(s: &GalleryState, cx: &UiCtx) -> El {
    let sizes = [
        (ComponentSize::Large, "Large"),
        (ComponentSize::Default, "Default"),
        (ComponentSize::Small, "Small"),
    ];
    let densities = [
        (DensityProfile::Standard, "Standard"),
        (DensityProfile::Compact, "Compact"),
        (DensityProfile::DesktopCompact, "DesktopCompact"),
        (DensityProfile::IdeDense, "IdeDense"),
    ];
    let sz = s.cfg_size;
    let dens = s.cfg_density;

    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(text("Size:").font(cx.theme().font_sm()).color(cx.theme().text_color_secondary))
                .children(sizes.into_iter().map(|(val, lbl)| {
                    Button::new(lbl)
                        .key(format!("cfg-sz-{lbl}"))
                        .size(ComponentSize::Small)
                        .primary()
                        .plain(sz != val)
                        .on_press(move |st: &mut GalleryState| st.cfg_size = val)
                        .build(cx)
                })),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    text("Density:")
                        .font(cx.theme().font_sm())
                        .color(cx.theme().text_color_secondary),
                )
                .children(densities.into_iter().map(|(val, lbl)| {
                    Button::new(lbl)
                        .key(format!("cfg-dens-{lbl}"))
                        .size(ComponentSize::Small)
                        .success()
                        .plain(dens != val)
                        .on_press(move |st: &mut GalleryState| st.cfg_density = val)
                        .build(cx)
                })),
        )
        .child(
            ConfigProviderWidget::new()
                .size(sz)
                .density(dens)
                .child(|scx| {
                    let t = scx.theme();
                    let active_h = t.size_height(t.component_size);
                    col()
                        .w_full()
                        .padding(16.0)
                        .gap(10.0)
                        .radius(t.border_radius_base)
                        .fill(t.fill_color_light)
                        .border(1.0, t.border_color_lighter)
                        .child(
                            text(format!(
                                "control_height = {:.0}px · font_size = {:.0}px · border_radius = {:.0}px · active_height = {:.0}px",
                                t.control_height, t.font_size_base, t.border_radius_base, active_h
                            ))
                            .font(t.font_tabular(t.font_size_small))
                            .color(t.text_color_regular)
                            .selectable(true),
                        )
                        .child(
                            row()
                                .flex_wrap()
                                .gap(10.0)
                                .center_y()
                                .child(Button::new("Scoped Primary").key("cfg-sd-pri").primary().build(scx))
                                .child(Button::new("Scoped Default").key("cfg-sd-def").build(scx))
                                .child(Button::new("Scoped Round").key("cfg-sd-rnd").round(true).build(scx)),
                        )
                })
                .build(cx),
        )
}

fn build_button_config(s: &GalleryState, cx: &UiCtx) -> El {
    let types = [
        ButtonType::Default,
        ButtonType::Primary,
        ButtonType::Success,
        ButtonType::Warning,
        ButtonType::Danger,
    ];
    let active_ty = types[s.cfg_btn_type % types.len()];

    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(toggle_btn("autoInsertSpace", s.cfg_auto_insert_space, |st| st.cfg_auto_insert_space = !st.cfg_auto_insert_space, cx))
                .child(toggle_btn("plain", s.cfg_plain, |st| st.cfg_plain = !st.cfg_plain, cx))
                .child(toggle_btn("round", s.cfg_round, |st| st.cfg_round = !st.cfg_round, cx))
                .child(toggle_btn("text", s.cfg_text, |st| st.cfg_text = !st.cfg_text, cx))
                .child(toggle_btn("dashed", s.cfg_dashed, |st| st.cfg_dashed = !st.cfg_dashed, cx))
                .child(
                    Button::new("Cycle Type")
                        .key("cfg-btn-cycle-type")
                        .size(ComponentSize::Small)
                        .on_press(|st: &mut GalleryState| st.cfg_btn_type = (st.cfg_btn_type + 1) % 5)
                        .build(cx),
                ),
        )
        .child(
            row().pt(4.0).child(
                Button::new("中文")
                    .key("cfg-btn-preview")
                    .button_type(active_ty)
                    .auto_insert_space(s.cfg_auto_insert_space)
                    .plain(s.cfg_plain)
                    .round(s.cfg_round)
                    .text(s.cfg_text)
                    .dashed(s.cfg_dashed)
                    .build(cx),
            ),
        )
}

fn build_card_config(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let shadow = store.get_or_insert_with(&scope, "cfg-card-shadow", || CardShadowConfig::Always);

    let st_rg = store;
    let sc_rg = scope;

    col()
        .w_full()
        .gap(12.0)
        .child(
            text("Shadow:")
                .font(cx.theme().font_sm())
                .color(cx.theme().text_color_regular),
        )
        .child(
            RadioGroup::new()
                .key("cfg-card-shadow-rg")
                .model_value(shadow.as_str())
                .options([
                    RadioOption::new("always", "always"),
                    RadioOption::new("hover", "hover"),
                    RadioOption::new("never", "never"),
                ])
                .on_change_any(move |_, val, _| {
                    let next = match val {
                        "hover" => CardShadowConfig::Hover,
                        "never" => CardShadowConfig::Never,
                        _ => CardShadowConfig::Always,
                    };
                    st_rg.set(&sc_rg, "cfg-card-shadow", next);
                })
                .build(cx),
        )
        .child(Divider::new().margin(4.0).build(cx))
        .child(
            ConfigProviderWidget::new()
                .card(CardConfig::new().shadow(shadow))
                .child(|scx| Card::new().key("cfg-card-preview").body("Card desu!").build(scx))
                .build(cx),
        )
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct CfgDialogDemoState {
    open: bool,
    align_center: bool,
    draggable: bool,
    overflow: bool,
    enable_transition: bool,
    object_transition: bool,
}

fn build_dialog_config(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let st = store.get_or_insert_with(&scope, "cfg-dialog-state", CfgDialogDemoState::default);

    let mut dlg_cfg = DialogConfig::new()
        .align_center(st.align_center)
        .draggable(st.draggable)
        .overflow(st.overflow);
    let transition_label = if st.enable_transition {
        if st.object_transition {
            dlg_cfg = dlg_cfg.transition("js-scale-origin");
            Some("Using custom transition config: js-scale-origin")
        } else {
            dlg_cfg = dlg_cfg.transition("dialog-bounce");
            Some("Using string transition name: dialog-bounce")
        }
    } else {
        None
    };

    let s1 = store.clone();
    let sc1 = scope.clone();
    let s2 = store.clone();
    let sc2 = scope.clone();
    let s3 = store.clone();
    let sc3 = scope.clone();
    let s4 = store.clone();
    let sc4 = scope.clone();
    let s5 = store.clone();
    let sc5 = scope.clone();
    let s6 = store.clone();
    let sc6 = scope.clone();
    let s7 = store;
    let sc7 = scope;

    let mut body = col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    Switch::new()
                        .key("cfg-dlg-align-center")
                        .checked(st.align_center)
                        .active_text("alignCenter")
                        .on_change_handler(move |v, _| {
                            let val = v.as_bool().unwrap_or(false);
                            s1.update(&sc1, "cfg-dialog-state", CfgDialogDemoState::default, |d| {
                                d.align_center = val;
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .child(
                    Switch::new()
                        .key("cfg-dlg-draggable")
                        .checked(st.draggable)
                        .active_text("draggable")
                        .on_change_handler(move |v, _| {
                            let val = v.as_bool().unwrap_or(false);
                            s2.update(&sc2, "cfg-dialog-state", CfgDialogDemoState::default, |d| {
                                d.draggable = val;
                            });
                        })
                        .build(cx),
                )
                .child(
                    Switch::new()
                        .key("cfg-dlg-overflow")
                        .checked(st.overflow)
                        .disabled(!st.draggable)
                        .active_text("overflow")
                        .on_change_handler(move |v, _| {
                            let val = v.as_bool().unwrap_or(false);
                            s3.update(&sc3, "cfg-dialog-state", CfgDialogDemoState::default, |d| {
                                d.overflow = val;
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .child(
                    Switch::new()
                        .key("cfg-dlg-enable-tr")
                        .checked(st.enable_transition)
                        .active_text("enable transition")
                        .on_change_handler(move |v, _| {
                            let val = v.as_bool().unwrap_or(false);
                            s4.update(&sc4, "cfg-dialog-state", CfgDialogDemoState::default, |d| {
                                d.enable_transition = val;
                            });
                        })
                        .build(cx),
                )
                .child(
                    Switch::new()
                        .key("cfg-dlg-tr-kind")
                        .checked(st.object_transition)
                        .disabled(!st.enable_transition)
                        .active_text("transition: object")
                        .inactive_text("transition: string")
                        .on_change_handler(move |v, _| {
                            let val = v.as_bool().unwrap_or(false);
                            s5.update(&sc5, "cfg-dialog-state", CfgDialogDemoState::default, |d| {
                                d.object_transition = val;
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            row()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new("Open Dialog")
                        .key("cfg-dlg-open-btn")
                        .primary()
                        .size(ComponentSize::Small)
                        .on_press_any(move |_| {
                            s6.update(&sc6, "cfg-dialog-state", CfgDialogDemoState::default, |d| {
                                d.open = true;
                            });
                        })
                        .build(cx),
                ),
        )
        .child(
            ConfigProviderWidget::new()
                .dialog(dlg_cfg)
                .child(move |scx| {
                    let is_open = st.open;
                    Dialog::new("cfg-provider-dlg")
                        .open(is_open)
                        .title("Dialog Title")
                        .body("Dialog Content")
                        .destroy_on_close(true)
                        .focus_return("cfg-dlg-open-btn")
                        .on_close_any(move |_| {
                            s7.update(&sc7, "cfg-dialog-state", CfgDialogDemoState::default, |d| {
                                d.open = false;
                            });
                        })
                        .build(scx)
                })
                .build(cx),
        );

    if let Some(note) = transition_label {
        body = body.child(
            text(note)
                .font(cx.theme().font_extra_small())
                .color(cx.theme().text_color_secondary)
                .selectable(true),
        );
    }
    body
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CfgEmptyValuesState {
    value1: Option<String>,
    value2: Option<String>,
    last_cleared: String,
}

impl Default for CfgEmptyValuesState {
    fn default() -> Self {
        Self {
            value1: Some(String::new()),
            value2: Some(String::new()),
            last_cleared: String::from("(none yet)"),
        }
    }
}

fn build_empty_values_config(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let st = store.get_or_insert_with(&scope, "cfg-empty-state", CfgEmptyValuesState::default);

    ConfigProviderWidget::new()
        .empty_values([""])
        .value_on_clear(None::<&str>)
        .child(move |scx| {
            let t = scx.theme();
            let ev_cfg = &t.component_config.empty_values;
            let clear_display = match &ev_cfg.value_on_clear {
                Some(None) => "null",
                Some(Some(s)) => s.as_str(),
                None => "(inherit)",
            };
            let msg_ctrl = MessageController::for_ctx_keyed(scx, "cfg-empty-msg-queue");
            msg_ctrl.emit_all(scx);

            let options = [
                SelectOption::new("", "All"),
                SelectOption::new("Option1", "Option1"),
                SelectOption::new("Option2", "Option2"),
                SelectOption::new("Option3", "Option3"),
                SelectOption::new("Option4", "Option4"),
                SelectOption::new("Option5", "Option5"),
            ];

            let s1 = store.clone();
            let sc1 = scope.clone();
            let s1c = store.clone();
            let sc1c = scope.clone();
            let m1 = msg_ctrl.clone();
            let s2 = store.clone();
            let sc2 = scope.clone();
            let s2c = store;
            let sc2c = scope;
            let m2 = msg_ctrl;

            col()
                .w_full()
                .gap(12.0)
                .child(
                    row()
                        .flex_wrap()
                        .gap(16.0)
                        .center_y()
                        .child(
                            Select::new("cfg-empty-sel1")
                                .width(240.0)
                                .clearable(true)
                                .allow_empty_value(true)
                                .placeholder("Select")
                                .value_opt(st.value1.clone())
                                .options(options.clone())
                                .on_change_any(move |val, _| {
                                    s1.update(
                                        &sc1,
                                        "cfg-empty-state",
                                        CfgEmptyValuesState::default,
                                        |d| d.value1 = Some(val.to_owned()),
                                    );
                                })
                                .on_clear_any(move |_| {
                                    s1c.update(
                                        &sc1c,
                                        "cfg-empty-state",
                                        CfgEmptyValuesState::default,
                                        |d| {
                                            d.value1 = None;
                                            d.last_cleared = String::from("null (inherited)");
                                        },
                                    );
                                    let _ = m1.push(MessageItem::info("The clear value is: null"));
                                })
                                .build(scx),
                        )
                        .child(
                            Select::new("cfg-empty-sel2")
                                .width(240.0)
                                .clearable(true)
                                .allow_empty_value(true)
                                .placeholder("Select")
                                .value_opt(st.value2.clone())
                                .options(options)
                                .on_change_any(move |val, _| {
                                    s2.update(
                                        &sc2,
                                        "cfg-empty-state",
                                        CfgEmptyValuesState::default,
                                        |d| d.value2 = Some(val.to_owned()),
                                    );
                                })
                                .on_clear_any(move |_| {
                                    s2c.update(
                                        &sc2c,
                                        "cfg-empty-state",
                                        CfgEmptyValuesState::default,
                                        |d| {
                                            d.value2 = None;
                                            d.last_cleared = String::from("undefined (explicit)");
                                        },
                                    );
                                    let _ =
                                        m2.push(MessageItem::info("The clear value is: undefined"));
                                })
                                .build(scx),
                        ),
                )
                .child(
                    row()
                        .flex_wrap()
                        .gap(8.0)
                        .center_y()
                        .child(pill_badge(
                            &format!("valueOnClear = {clear_display}"),
                            t.primary.light_9,
                            t.primary.base,
                            Some(t.primary.light_5),
                            scx,
                        ))
                        .child(
                            text(format!("Last clear: {}", st.last_cleared))
                                .font(t.font_sm())
                                .color(t.text_color_secondary)
                                .selectable(true),
                        ),
                )
        })
        .build(cx)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CfgLinkDemoState {
    link_type: LinkTypeConfig,
    underline: LinkUnderlineConfig,
}

impl Default for CfgLinkDemoState {
    fn default() -> Self {
        Self {
            link_type: LinkTypeConfig::Success,
            underline: LinkUnderlineConfig::Always,
        }
    }
}

fn build_link_config(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let st = store.get_or_insert_with(&scope, "cfg-link-state", CfgLinkDemoState::default);

    let s1 = store.clone();
    let sc1 = scope.clone();
    let s2 = store;
    let sc2 = scope;

    let link_types = [
        ("primary", "primary"),
        ("success", "success"),
        ("warning", "warning"),
        ("info", "info"),
        ("danger", "danger"),
        ("default", "default"),
    ];
    let underline_opts = [
        ("always", "always"),
        ("never", "never"),
        ("hover", "hover"),
    ];

    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .child(
                    col()
                        .w(150.0)
                        .gap(4.0)
                        .child(
                            text("Type:")
                                .font(cx.theme().font_sm())
                                .color(cx.theme().text_color_regular),
                        )
                        .child(
                            Select::new("cfg-link-type-sel")
                                .width(150.0)
                                .value(st.link_type.as_str())
                                .options(
                                    link_types
                                        .into_iter()
                                        .map(|(v, l)| SelectOption::new(v, l)),
                                )
                                .on_change_any(move |val, _| {
                                    let next = match val {
                                        "primary" => LinkTypeConfig::Primary,
                                        "success" => LinkTypeConfig::Success,
                                        "warning" => LinkTypeConfig::Warning,
                                        "info" => LinkTypeConfig::Info,
                                        "danger" => LinkTypeConfig::Danger,
                                        _ => LinkTypeConfig::Default,
                                    };
                                    s1.update(
                                        &sc1,
                                        "cfg-link-state",
                                        CfgLinkDemoState::default,
                                        |d| d.link_type = next,
                                    );
                                })
                                .build(cx),
                        ),
                )
                .child(
                    col()
                        .w(150.0)
                        .gap(4.0)
                        .child(
                            text("Underline:")
                                .font(cx.theme().font_sm())
                                .color(cx.theme().text_color_regular),
                        )
                        .child(
                            Select::new("cfg-link-ul-sel")
                                .width(150.0)
                                .value(st.underline.as_str())
                                .options(
                                    underline_opts
                                        .into_iter()
                                        .map(|(v, l)| SelectOption::new(v, l)),
                                )
                                .on_change_any(move |val, _| {
                                    let next = match val {
                                        "always" => LinkUnderlineConfig::Always,
                                        "never" => LinkUnderlineConfig::Never,
                                        _ => LinkUnderlineConfig::Hover,
                                    };
                                    s2.update(
                                        &sc2,
                                        "cfg-link-state",
                                        CfgLinkDemoState::default,
                                        |d| d.underline = next,
                                    );
                                })
                                .build(cx),
                        ),
                ),
        )
        .child(Divider::new().margin(4.0).build(cx))
        .child(
            ConfigProviderWidget::new()
                .link(
                    LinkConfig::new()
                        .link_type(st.link_type)
                        .underline(st.underline),
                )
                .child(|scx| Link::new("Link desu!").key("cfg-link-preview").build(scx))
                .build(cx),
        )
}

fn build_message_config(cx: &UiCtx) -> El {
    let msg_cfg = MessageConfig::new()
        .max(3)
        .plain(true)
        .grouping(true)
        .show_close(true);

    ConfigProviderWidget::new()
        .message(msg_cfg)
        .child(|scx| {
            let t = scx.theme();
            let cfg = t.component_config.message.clone();
            let ctrl = MessageController::for_ctx_keyed(scx, "cfg-msg-queue")
                .with_max(cfg.max);
            ctrl.emit_all(scx);

            let open_ctrl = ctrl.clone();
            let open_cfg = cfg.clone();
            row()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    Button::new("OPEN")
                        .key("cfg-msg-open-btn")
                        .on_press_any(move |_| {
                            let mut item = MessageItem::info("This is a message from bottom.")
                                .placement(MessagePlacement::Bottom);
                            if let Some(plain) = open_cfg.plain {
                                item = item.plain(plain);
                            }
                            if let Some(grouping) = open_cfg.grouping {
                                item = item.grouping(grouping);
                            }
                            if let Some(show_close) = open_cfg.show_close {
                                item = item.show_close(show_close);
                            }
                            if let Some(dur) = open_cfg.duration_ms {
                                item = item.duration(dur);
                            }
                            if let Some(off) = open_cfg.offset {
                                item = item.offset(off);
                            }
                            let _ = open_ctrl.push(item);
                        })
                        .build(scx),
                )
                .child(pill_badge(
                    &format!("max = {}", cfg.max.unwrap_or(0)),
                    t.fill_color_light,
                    t.text_color_regular,
                    Some(t.border_color_lighter),
                    scx,
                ))
                .child(pill_badge(
                    &format!("plain = {}", cfg.plain.unwrap_or(false)),
                    t.primary.light_9,
                    t.primary.base,
                    Some(t.primary.light_5),
                    scx,
                ))
                .child(pill_badge(
                    &format!("grouping = {}", cfg.grouping.unwrap_or(false)),
                    t.fill_color_light,
                    t.text_color_regular,
                    Some(t.border_color_lighter),
                    scx,
                ))
        })
        .build(cx)
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CfgTableDemoState {
    show_overflow_tooltip: bool,
    tooltip_effect: String,
}

impl Default for CfgTableDemoState {
    fn default() -> Self {
        Self {
            show_overflow_tooltip: true,
            tooltip_effect: String::from("dark"),
        }
    }
}

#[derive(Clone)]
struct CfgTableUser {
    date: &'static str,
    name: &'static str,
    address: &'static str,
}

fn build_table_config(cx: &UiCtx) -> El {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    let st = store.get_or_insert_with(&scope, "cfg-table-state", CfgTableDemoState::default);

    let s1 = store.clone();
    let sc1 = scope.clone();
    let s2 = store;
    let sc2 = scope;

    let rows = vec![
        CfgTableUser {
            date: "2016-05-04",
            name: "Aleyna Kutzner",
            address: "Lohrbergstr. 86c, Süd Lilli, Saarland",
        },
        CfgTableUser {
            date: "2016-05-03",
            name: "Helen Jacobi",
            address: "760 A Street, South Frankfield, Illinois",
        },
        CfgTableUser {
            date: "2016-05-02",
            name: "Brandon Deckert",
            address: "Arnold-Ohletz-Str. 41a, Alt Malinascheid, Thüringen",
        },
        CfgTableUser {
            date: "2016-05-01",
            name: "Margie Smith",
            address: "23618 Windsor Drive, West Ricardoview, Idaho",
        },
    ];

    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .center_y()
                .child(
                    Checkbox::new("showOverflowTooltip")
                        .key("cfg-tbl-tip-cb")
                        .checked(st.show_overflow_tooltip)
                        .on_change_any(move |_, checked, _| {
                            s1.update(
                                &sc1,
                                "cfg-table-state",
                                CfgTableDemoState::default,
                                |d| d.show_overflow_tooltip = checked,
                            );
                        })
                        .build(cx),
                )
                .child(
                    Select::new("cfg-tbl-effect-sel")
                        .width(150.0)
                        .value(st.tooltip_effect.clone())
                        .options([
                            SelectOption::new("dark", "dark"),
                            SelectOption::new("light", "light"),
                        ])
                        .on_change_any(move |val, _| {
                            s2.update(
                                &sc2,
                                "cfg-table-state",
                                CfgTableDemoState::default,
                                |d| d.tooltip_effect = val.to_owned(),
                            );
                        })
                        .build(cx),
                ),
        )
        .child(Divider::new().margin(4.0).build(cx))
        .child(
            ConfigProviderWidget::new()
                .table(TableConfig::new().show_overflow_tooltip(st.show_overflow_tooltip))
                .child(move |scx| {
                    let inherited_tip = scx
                        .theme()
                        .component_config
                        .table
                        .show_overflow_tooltip
                        .unwrap_or(false);
                    Table::new(rows)
                        .key("cfg-tbl-preview")
                        .row_key(|r, _| r.date.to_owned())
                        .selectable(true)
                        .column(TableColumn::selection())
                        .column(
                            TableColumn::new("date", "Date")
                                .width(120.0)
                                .value(|r: &CfgTableUser| r.date.to_owned()),
                        )
                        .column(
                            TableColumn::new("name", "Name")
                                .width(120.0)
                                .value(|r: &CfgTableUser| r.name.to_owned()),
                        )
                        .column(
                            TableColumn::new("addr_inh", "Address (inherited from config-provider)")
                                .width(260.0)
                                .show_overflow_tooltip(inherited_tip)
                                .value(|r: &CfgTableUser| r.address.to_owned()),
                        )
                        .column(
                            TableColumn::new("addr_exp", "Address (explicit false)")
                                .show_overflow_tooltip(false)
                                .value(|r: &CfgTableUser| r.address.to_owned()),
                        )
                        .build(scx)
                })
                .build(cx),
        )
}

fn toggle_btn(label: &str, active: bool, on_toggle: fn(&mut GalleryState), cx: &UiCtx) -> El {
    Button::new(format!("{}: {}", label, if active { "ON" } else { "OFF" }))
        .key(format!("cfg-tog-{label}"))
        .size(ComponentSize::Small)
        .primary()
        .plain(!active)
        .on_press(on_toggle)
        .build(cx)
}

const CONFIG_PROVIDER_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "dark", desc: "Override light/dark mode for subtree", ty: "bool", default: "inherit" },
    ApiRow { name: "primary", desc: "Override primary seed color", ty: "Color", default: "inherit" },
    ApiRow { name: "size", desc: "Override default ComponentSize", ty: "ComponentSize", default: "inherit" },
    ApiRow { name: "density", desc: "Override desktop DensityProfile", ty: "DensityProfile", default: "inherit" },
    ApiRow { name: "locale", desc: "Override active ElLocale pack", ty: "ElLocale", default: "inherit" },
    ApiRow { name: "motion", desc: "Enable/disable subtree transitions", ty: "bool", default: "inherit" },
    ApiRow { name: "border_radius", desc: "Override base corner radius", ty: "f32", default: "inherit" },
    ApiRow { name: "font_size", desc: "Override base font size", ty: "f32", default: "inherit" },
    ApiRow { name: "button", desc: "Merge global ButtonConfig defaults", ty: "ButtonConfig", default: "inherit" },
    ApiRow { name: "card", desc: "Merge global CardConfig defaults", ty: "CardConfig", default: "inherit" },
    ApiRow { name: "dialog", desc: "Merge global DialogConfig defaults", ty: "DialogConfig", default: "inherit" },
    ApiRow { name: "link", desc: "Merge global LinkConfig defaults", ty: "LinkConfig", default: "inherit" },
    ApiRow { name: "message", desc: "Merge global MessageConfig defaults", ty: "MessageConfig", default: "inherit" },
    ApiRow { name: "table", desc: "Merge global TableConfig defaults", ty: "TableConfig", default: "inherit" },
    ApiRow { name: "empty_values", desc: "Override emptyValues list for form fields", ty: "IntoIterator<String>", default: "inherit" },
    ApiRow { name: "value_on_clear", desc: "Override valueOnClear emitted on clear", ty: "Option<String>", default: "inherit" },
    ApiRow { name: "register_token", desc: "Pre-derive CustomToken on scoped theme", ty: "fn()", default: "-" },
];
