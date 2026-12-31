//! Interactive Element Plus `2.14.10` `Dialog` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/dialog/`:
//! `basic-usage`, `customization-content`, `customization-header`, `nested-dialog`,
//! `centered-content`, `align-center`, `destroy-on-close`, `draggable-dialog`,
//! `fullscreen`, `modal`, `events`, and `custom-animation`.

use element_plus_rune::basic::{Button, ButtonType};
use element_plus_rune::feedback::dialog::Dialog;
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, TxHandler, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const KEY_BASIC_OPEN: &str = "dialog-doc-basic-open";
const KEY_TABLE_OPEN: &str = "dialog-doc-table-open";
const KEY_FORM_OPEN: &str = "dialog-doc-form-open";
const KEY_FORM_ZONE: &str = "dialog-doc-form-zone";
const KEY_CUSTOM_HDR_OPEN: &str = "dialog-doc-custom-hdr-open";
const KEY_NESTED_OUTER_OPEN: &str = "dialog-doc-nested-outer-open";
const KEY_NESTED_INNER_OPEN: &str = "dialog-doc-nested-inner-open";
const KEY_CENTER_OPEN: &str = "dialog-doc-center-open";
const KEY_ALIGN_CENTER_OPEN: &str = "dialog-doc-align-center-open";
const KEY_DESTROY_OPEN: &str = "dialog-doc-destroy-open";
const KEY_DRAG_OPEN: &str = "dialog-doc-drag-open";
const KEY_DRAG_OVERFLOW_OPEN: &str = "dialog-doc-drag-overflow-open";
const KEY_DRAG_CUSTOM_OPEN: &str = "dialog-doc-drag-custom-open";
const KEY_FULLSCREEN_OPEN: &str = "dialog-doc-fullscreen-open";
const KEY_MODAL_OPEN: &str = "dialog-doc-modal-open";
const KEY_MODAL_BG_CLICKS: &str = "dialog-doc-modal-bg-clicks";
const KEY_EVENTS_STATE: &str = "dialog-doc-events-state";
const KEY_ANIM_STATE: &str = "dialog-doc-anim-state";

#[derive(Clone, Debug)]
struct EventsDemoState {
    open: bool,
    log: Vec<String>,
}

impl Default for EventsDemoState {
    fn default() -> Self {
        Self {
            open: false,
            log: Vec::new(),
        }
    }
}

#[derive(Clone, Debug)]
struct AnimDemoState {
    open: bool,
    motion_enabled: bool,
    mode_label: &'static str,
}

impl Default for AnimDemoState {
    fn default() -> Self {
        Self {
            open: false,
            motion_enabled: true,
            mode_label: "Default Motion",
        }
    }
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "在保留当前页面状态的情况下，告知用户并承载相关操作，完整对齐 Element Plus 2.14.10 的模态遮罩、居中、拖拽、全屏、自定义头部与嵌套弹窗。"
    } else {
        "Inform users while preserving page state. Full Element Plus 2.14.10 parity with modal scrim, centered layout, 1:1 draggable header (Escape rollback), fullscreen, custom slots, and nested dialogs."
    };

    col()
        .key("ep-doc-dialog")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "dialog-demo-basic",
            if is_zh { "基础用法 (basic-usage)" } else { "Basic usage" },
            if is_zh {
                "打开一个宽 500px 的模态对话框，支持点击关闭按钮、遮罩或按 Escape 关闭并自动归还焦点。"
            } else {
                "Opens a 500px modal Dialog with header, body, and footer slots. Dismiss via close button, scrim click, or Escape with automatic focus return."
            },
            build_basic_usage(cx),
            cx,
        ))
        .child(demo_card(
            "dialog-demo-customization-content",
            if is_zh { "自定义内容 (customization-content)" } else { "Customized content" },
            if is_zh {
                "在对话框内嵌数据表格或表单选择区域。"
            } else {
                "Embed structured tables or interactive form controls inside the Dialog body slot."
            },
            build_customization_content(cx),
            cx,
        ))
        .child(demo_card(
            "dialog-demo-customization-header",
            if is_zh { "自定义头部 (customization-header)" } else { "Customized header" },
            if is_zh {
                "隐藏默认关闭按钮，通过 `header_with_close` 获取关闭处理器并渲染自定义操作按钮。"
            } else {
                "Hide the built-in close button and render a custom header using `header_with_close` with the wired close handler."
            },
            build_customization_header(cx),
            cx,
        ))
        .child(demo_card(
            "dialog-demo-nested",
            if is_zh { "嵌套对话框 (nested-dialog)" } else { "Nested Dialog" },
            if is_zh {
                "内层对话框自动堆叠于外层之上，按 Escape 优先关闭最顶层弹窗。"
            } else {
                "An inner Dialog nested inside the outer Dialog's body automatically renders on top; Escape dismisses the topmost layer first."
            },
            build_nested_dialog(cx),
            cx,
        ))
        .child(demo_card(
            "dialog-demo-centered-content",
            if is_zh { "居中布局 (centered-content)" } else { "Centered content" },
            if is_zh {
                "启用 `center(true)` 将头部与底部居中对齐，主体文本维持默认左对齐。"
            } else {
                "Set `center(true)` to center the header and footer while keeping body alignment untouched."
            },
            build_centered_content(cx),
            cx,
        ))
        .child(demo_card(
            "dialog-demo-align-center",
            if is_zh { "水平垂直居中 (align-center)" } else { "Align center" },
            if is_zh {
                "启用 `align_center(true)` 让对话框相对视口水平垂直居中。"
            } else {
                "Set `align_center(true)` to center the dialog both horizontally and vertically in the viewport."
            },
            build_align_center(cx),
            cx,
        ))
        .child(demo_card(
            "dialog-demo-destroy-on-close",
            if is_zh { "关闭时销毁 (destroy-on-close)" } else { "Destroy on close" },
            if is_zh {
                "关闭后销毁内容并重置拖拽偏移状态。"
            } else {
                "Unmounts slot content and resets transient drag state whenever the dialog closes."
            },
            build_destroy_on_close(cx),
            cx,
        ))
        .child(demo_card(
            "dialog-demo-draggable",
            if is_zh { "可拖拽对话框 (draggable-dialog)" } else { "Draggable Dialog" },
            if is_zh {
                "拖动头部实现 1:1 跟随（默认限制在视口内），拖拽中按 Escape 可精确回滚；支持 `overflow` 与自定义拖拽样式。"
            } else {
                "Drag the header 1:1 with zero drift (clamped to viewport by default). Press Escape mid-drag to roll back without closing."
            },
            build_draggable_dialog(cx),
            cx,
        ))
        .child(demo_card(
            "dialog-demo-fullscreen",
            if is_zh { "全屏对话框 (fullscreen)" } else { "Fullscreen" },
            if is_zh {
                "启用 `fullscreen(true)` 铺满整个视口，圆角归零且主体区域支持滚动。"
            } else {
                "Set `fullscreen(true)` to fill the entire viewport with zero border radius and scrollable body content."
            },
            build_fullscreen(cx),
            cx,
        ))
        .child(demo_card(
            "dialog-demo-modal",
            if is_zh { "无遮罩穿透 (modal)" } else { "Modal penetrable" },
            if is_zh {
                "设置 `modal(false)` 与 `modal_penetrable(true)` 时，对话框打开期间仍可点击页面背景按钮。"
            } else {
                "With `modal(false)` and `modal_penetrable(true)`, background controls remain interactive while the dialog is open."
            },
            build_modal(cx),
            cx,
        ))
        .child(demo_card(
            "dialog-demo-events",
            if is_zh { "事件回调 (events)" } else { "Events" },
            if is_zh {
                "实时记录 `before_close`、`on_close` 与 `on_open_change` 生命周期回调。"
            } else {
                "Live log recording `before_close`, `on_close`, and `on_open_change` lifecycle callbacks."
            },
            build_events(cx),
            cx,
        ))
        .child(demo_card(
            "dialog-demo-custom-animation",
            if is_zh { "动效与减弱动态效果 (custom-animation)" } else { "Custom animation" },
            if is_zh {
                "对比标准平滑进出场动效与 `motion(false)` 即时切换。"
            } else {
                "Compare smooth modal scale+fade transitions against `motion(false)` instant snap via scoped `ConfigProvider`."
            },
            build_custom_animation(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Dialog 属性与事件" } else { "Dialog Attributes & Events" },
            DIALOG_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic-usage" | "basic" => build_basic_usage(cx),
        "customization-content" => build_customization_content(cx),
        "customization-header" => build_customization_header(cx),
        "nested-dialog" | "nested" => build_nested_dialog(cx),
        "centered-content" | "centered" => build_centered_content(cx),
        "align-center" => build_align_center(cx),
        "destroy-on-close" => build_destroy_on_close(cx),
        "draggable-dialog" | "draggable" => build_draggable_dialog(cx),
        "fullscreen" => build_fullscreen(cx),
        "modal" => build_modal(cx),
        "events" => build_events(cx),
        "custom-animation" => build_custom_animation(cx),
        _ => return None,
    })
}

fn flag_getter(cx: &UiCtx, key: &str) -> bool {
    cx.store().get_or_insert_with(cx.scope(), key, || false)
}

fn flag_setter(cx: &UiCtx, key: &'static str, value: bool) -> TxHandler {
    let store = cx.store().clone();
    let scope = cx.scope().to_owned();
    TxHandler::any(move |_| {
        store.set(&scope, key, value);
    })
}

fn dialog_footer_buttons(close_key: &str, close: TxHandler, cx: &UiCtx) -> El {
    row()
        .gap(8.0)
        .child(
            Button::new("Cancel")
                .key(format!("{close_key}-cancel"))
                .on_press_handler(close.clone())
                .build(cx),
        )
        .child(
            Button::new("Confirm")
                .key(format!("{close_key}-confirm"))
                .primary()
                .on_press_handler(close)
                .build(cx),
        )
}

fn build_basic_usage(cx: &UiCtx) -> El {
    let open = flag_getter(cx, KEY_BASIC_OPEN);
    let close = flag_setter(cx, KEY_BASIC_OPEN, false);
    let close_for_footer = close.clone();
    let open_btn = Button::new("Click to open the Dialog")
        .key("dlg-basic-trigger")
        .plain(true)
        .on_press_handler(flag_setter(cx, KEY_BASIC_OPEN, true))
        .build(cx);

    let dlg = Dialog::new("dlg-basic")
        .open(open)
        .title("Tips")
        .width(500)
        .focus_return("dlg-basic-trigger")
        .body("This is a message")
        .footer(Slot::render(move |icx| {
            dialog_footer_buttons("dlg-basic", close_for_footer.clone(), icx)
        }))
        .on_close_handler(close)
        .build(cx);

    row().child(open_btn).child(dlg)
}

fn build_customization_content(cx: &UiCtx) -> El {
    let table_open = flag_getter(cx, KEY_TABLE_OPEN);
    let form_open = flag_getter(cx, KEY_FORM_OPEN);
    let selected_zone = cx
        .store()
        .get_or_insert_with(cx.scope(), KEY_FORM_ZONE, || String::from("Shanghai"));
    let close_table = flag_setter(cx, KEY_TABLE_OPEN, false);
    let close_form = flag_setter(cx, KEY_FORM_OPEN, false);
    let close_form_footer = close_form.clone();

    let table_dlg = Dialog::new("dlg-table")
        .open(table_open)
        .title("Shipping address")
        .width(720)
        .focus_return("dlg-table-trigger")
        .body(Slot::render(|icx| {
            let theme = icx.theme();
            let rows_data = [
                ("2016-05-02", "John Smith", "No.1518, Jinshajiang Road, Putuo District"),
                ("2016-05-04", "John Smith", "No.1518, Jinshajiang Road, Putuo District"),
                ("2016-05-01", "John Smith", "No.1518, Jinshajiang Road, Putuo District"),
                ("2016-05-03", "John Smith", "No.1518, Jinshajiang Road, Putuo District"),
            ];
            let header = row()
                .w_full()
                .py(8.0)
                .px(12.0)
                .gap(12.0)
                .fill(theme.fill_color_light)
                .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
                .child(el().w(110.0).child(text("Date").font(theme.font_strong())))
                .child(el().w(120.0).child(text("Name").font(theme.font_strong())))
                .child(el().grow(1.0).min_w(0.0).child(text("Address").font(theme.font_strong())));
            col()
                .w_full()
                .radius(theme.border_radius_base)
                .border(1.0, theme.border_color_lighter)
                .child(header)
                .children(rows_data.iter().enumerate().map(|(i, &(d, n, a))| {
                    row()
                        .key(format!("dlg-tbl-row-{i}"))
                        .w_full()
                        .py(8.0)
                        .px(12.0)
                        .gap(12.0)
                        .border_sides([0.0, 0.0, 1.0, 0.0], theme.border_color_lighter)
                        .child(el().w(110.0).child(text(d).font(theme.font_sm())))
                        .child(el().w(120.0).child(text(n).font(theme.font_sm())))
                        .child(
                            el().grow(1.0)
                                .min_w(0.0)
                                .child(text(a).font(theme.font_sm()).wrap()),
                        )
                }))
        }))
        .on_close_handler(close_table)
        .build(cx);

    let store_sh = cx.store().clone();
    let scope_sh = cx.scope().to_owned();
    let store_bj = cx.store().clone();
    let scope_bj = cx.scope().to_owned();
    let zone_for_body = selected_zone.clone();

    let form_dlg = Dialog::new("dlg-form")
        .open(form_open)
        .title("Shipping address")
        .width(500)
        .focus_return("dlg-form-trigger")
        .body(Slot::render(move |icx| {
            let theme = icx.theme();
            let s_sh = store_sh.clone();
            let sc_sh = scope_sh.clone();
            let s_bj = store_bj.clone();
            let sc_bj = scope_bj.clone();
            col()
                .w_full()
                .gap(14.0)
                .child(
                    row()
                        .w_full()
                        .gap(12.0)
                        .center_y()
                        .child(
                            el().w(130.0)
                                .child(text("Promotion name").font(theme.font_base())),
                        )
                        .child(
                            el().grow(1.0)
                                .h(theme.control_height)
                                .px(10.0)
                                .center_y()
                                .radius(theme.border_radius_base)
                                .border(1.0, theme.border_color)
                                .child(
                                    text("Spring Release Promo")
                                        .font(theme.font_base())
                                        .color(theme.text_color_regular),
                                ),
                        ),
                )
                .child(
                    row()
                        .w_full()
                        .gap(12.0)
                        .center_y()
                        .child(el().w(130.0).child(text("Zones").font(theme.font_base())))
                        .child(
                            row()
                                .gap(8.0)
                                .flex_wrap()
                                .child(
                                    Button::new("Zone No.1 (Shanghai)")
                                        .key("dlg-form-zone-sh")
                                        .size(ComponentSize::Small)
                                        .primary()
                                        .plain(zone_for_body != "Shanghai")
                                        .on_press_any(move |_| {
                                            s_sh.set(&sc_sh, KEY_FORM_ZONE, String::from("Shanghai"));
                                        })
                                        .build(icx),
                                )
                                .child(
                                    Button::new("Zone No.2 (Beijing)")
                                        .key("dlg-form-zone-bj")
                                        .size(ComponentSize::Small)
                                        .primary()
                                        .plain(zone_for_body != "Beijing")
                                        .on_press_any(move |_| {
                                            s_bj.set(&sc_bj, KEY_FORM_ZONE, String::from("Beijing"));
                                        })
                                        .build(icx),
                                ),
                        ),
                )
        }))
        .footer(Slot::render(move |icx| {
            dialog_footer_buttons("dlg-form", close_form_footer.clone(), icx)
        }))
        .on_close_handler(close_form)
        .build(cx);

    row()
        .flex_wrap()
        .gap(10.0)
        .child(
            Button::new("Open a Table nested Dialog")
                .key("dlg-table-trigger")
                .plain(true)
                .on_press_handler(flag_setter(cx, KEY_TABLE_OPEN, true))
                .build(cx),
        )
        .child(
            Button::new("Open a Form nested Dialog")
                .key("dlg-form-trigger")
                .plain(true)
                .on_press_handler(flag_setter(cx, KEY_FORM_OPEN, true))
                .build(cx),
        )
        .child(table_dlg)
        .child(form_dlg)
}

fn build_customization_header(cx: &UiCtx) -> El {
    let open = flag_getter(cx, KEY_CUSTOM_HDR_OPEN);
    let close = flag_setter(cx, KEY_CUSTOM_HDR_OPEN, false);

    let dlg = Dialog::new("dlg-custom-hdr")
        .open(open)
        .show_close(false)
        .width(500)
        .focus_return("dlg-custom-hdr-trigger")
        .header_with_close(|icx, close_h| {
            let theme = icx.theme();
            row()
                .w_full()
                .justify_between()
                .center_y()
                .gap(16.0)
                .child(
                    text("This is a custom header!")
                        .font(theme.font_lg())
                        .color(theme.text_color_primary),
                )
                .child(
                    Button::new("Close")
                        .key("dlg-custom-hdr-close-btn")
                        .button_type(ButtonType::Danger)
                        .icon(&icons::CIRCLE_CLOSE_FILLED)
                        .on_press_handler(close_h)
                        .build(icx),
                )
        })
        .body("This is dialog content.")
        .on_close_handler(close)
        .build(cx);

    row()
        .child(
            Button::new("Open Dialog with customized header")
                .key("dlg-custom-hdr-trigger")
                .plain(true)
                .on_press_handler(flag_setter(cx, KEY_CUSTOM_HDR_OPEN, true))
                .build(cx),
        )
        .child(dlg)
}

fn build_nested_dialog(cx: &UiCtx) -> El {
    let outer_open = flag_getter(cx, KEY_NESTED_OUTER_OPEN);
    let inner_open = flag_getter(cx, KEY_NESTED_INNER_OPEN);
    let close_outer = flag_setter(cx, KEY_NESTED_OUTER_OPEN, false);
    let open_inner = flag_setter(cx, KEY_NESTED_INNER_OPEN, true);
    let close_inner = flag_setter(cx, KEY_NESTED_INNER_OPEN, false);
    let close_outer_footer = close_outer.clone();

    let dlg = Dialog::new("dlg-nested-outer")
        .open(outer_open)
        .title("Outer Dialog")
        .width(720)
        .focus_return("dlg-nested-trigger")
        .body(Slot::render(move |icx| {
            let ci = close_inner.clone();
            col()
                .gap(8.0)
                .child(text("This is the outer Dialog").font(icx.theme().font_base()))
                .child(
                    Dialog::new("dlg-nested-inner")
                        .open(inner_open)
                        .title("Inner Dialog")
                        .width(460)
                        .body("This is the inner Dialog")
                        .on_close_handler(ci)
                        .build(icx),
                )
        }))
        .footer(Slot::render(move |icx| {
            row()
                .gap(8.0)
                .child(
                    Button::new("Cancel")
                        .key("dlg-nested-cancel")
                        .on_press_handler(close_outer_footer.clone())
                        .build(icx),
                )
                .child(
                    Button::new("Open the inner Dialog")
                        .key("dlg-nested-open-inner")
                        .primary()
                        .on_press_handler(open_inner.clone())
                        .build(icx),
                )
        }))
        .on_close_handler(close_outer)
        .build(cx);

    row()
        .child(
            Button::new("Open the outer Dialog")
                .key("dlg-nested-trigger")
                .plain(true)
                .on_press_handler(flag_setter(cx, KEY_NESTED_OUTER_OPEN, true))
                .build(cx),
        )
        .child(dlg)
}

fn build_centered_content(cx: &UiCtx) -> El {
    let open = flag_getter(cx, KEY_CENTER_OPEN);
    let close = flag_setter(cx, KEY_CENTER_OPEN, false);
    let close_footer = close.clone();

    let dlg = Dialog::new("dlg-center")
        .open(open)
        .title("Warning")
        .width(500)
        .center(true)
        .focus_return("dlg-center-trigger")
        .body("It should be noted that the content will not be aligned in center by default")
        .footer(Slot::render(move |icx| {
            dialog_footer_buttons("dlg-center", close_footer.clone(), icx)
        }))
        .on_close_handler(close)
        .build(cx);

    row()
        .child(
            Button::new("Click to open the Dialog")
                .key("dlg-center-trigger")
                .plain(true)
                .on_press_handler(flag_setter(cx, KEY_CENTER_OPEN, true))
                .build(cx),
        )
        .child(dlg)
}

fn build_align_center(cx: &UiCtx) -> El {
    let open = flag_getter(cx, KEY_ALIGN_CENTER_OPEN);
    let close = flag_setter(cx, KEY_ALIGN_CENTER_OPEN, false);
    let close_footer = close.clone();

    let dlg = Dialog::new("dlg-align-center")
        .open(open)
        .title("Warning")
        .width(500)
        .align_center(true)
        .focus_return("dlg-align-center-trigger")
        .body("Open the dialog from the center of the screen")
        .footer(Slot::render(move |icx| {
            dialog_footer_buttons("dlg-align-center", close_footer.clone(), icx)
        }))
        .on_close_handler(close)
        .build(cx);

    row()
        .child(
            Button::new("Click to open the Dialog")
                .key("dlg-align-center-trigger")
                .plain(true)
                .on_press_handler(flag_setter(cx, KEY_ALIGN_CENTER_OPEN, true))
                .build(cx),
        )
        .child(dlg)
}

fn build_destroy_on_close(cx: &UiCtx) -> El {
    let open = flag_getter(cx, KEY_DESTROY_OPEN);
    let close = flag_setter(cx, KEY_DESTROY_OPEN, false);
    let close_footer = close.clone();

    let dlg = Dialog::new("dlg-destroy")
        .open(open)
        .title("Notice")
        .width(500)
        .center(true)
        .destroy_on_close(true)
        .draggable(true)
        .focus_return("dlg-destroy-trigger")
        .body(Slot::render(|icx| {
            col()
                .gap(6.0)
                .child(
                    text("Notice: before the dialog is opened, this content is not rendered and transient drag offset resets on close.")
                        .font(icx.theme().font_base())
                        .wrap(),
                )
                .child(
                    text("Extra content (destroyed on close)")
                        .font(icx.theme().font_strong())
                        .color(icx.theme().text_color_primary),
                )
        }))
        .footer(Slot::render(move |icx| {
            dialog_footer_buttons("dlg-destroy", close_footer.clone(), icx)
        }))
        .on_close_handler(close)
        .build(cx);

    row()
        .child(
            Button::new("Click to open Dialog")
                .key("dlg-destroy-trigger")
                .plain(true)
                .on_press_handler(flag_setter(cx, KEY_DESTROY_OPEN, true))
                .build(cx),
        )
        .child(dlg)
}

fn build_draggable_dialog(cx: &UiCtx) -> El {
    let d1 = flag_getter(cx, KEY_DRAG_OPEN);
    let d2 = flag_getter(cx, KEY_DRAG_OVERFLOW_OPEN);
    let d3 = flag_getter(cx, KEY_DRAG_CUSTOM_OPEN);
    let c1 = flag_setter(cx, KEY_DRAG_OPEN, false);
    let c2 = flag_setter(cx, KEY_DRAG_OVERFLOW_OPEN, false);
    let c3 = flag_setter(cx, KEY_DRAG_CUSTOM_OPEN, false);
    let c1f = c1.clone();
    let c2f = c2.clone();
    let c3f = c3.clone();

    let dlg1 = Dialog::new("dlg-drag-basic")
        .open(d1)
        .title("Tips")
        .width(500)
        .draggable(true)
        .focus_return("dlg-drag-trigger-1")
        .body("It's a draggable Dialog. Drag the header; press Escape mid-drag to roll back.")
        .footer(Slot::render(move |icx| {
            dialog_footer_buttons("dlg-drag-basic", c1f.clone(), icx)
        }))
        .on_close_handler(c1)
        .build(cx);

    let dlg2 = Dialog::new("dlg-drag-overflow")
        .open(d2)
        .title("Tips")
        .width(500)
        .draggable(true)
        .overflow(true)
        .focus_return("dlg-drag-trigger-2")
        .body("It's an overflow draggable Dialog — it can move past viewport edges.")
        .footer(Slot::render(move |icx| {
            dialog_footer_buttons("dlg-drag-overflow", c2f.clone(), icx)
        }))
        .on_close_handler(c2)
        .build(cx);

    let dlg3 = Dialog::new("dlg-drag-custom")
        .open(d3)
        .title("Custom Dragging Style")
        .width(500)
        .draggable(true)
        .dragging_style(|panel, theme| {
            panel
                .border(2.0, theme.primary.base)
                .border_dash(6.0, 4.0)
                .opacity(0.65)
        })
        .focus_return("dlg-drag-trigger-3")
        .body("This dialog has custom dragging styles. Try dragging it to see the dashed border and opacity effect!")
        .footer(Slot::render(move |icx| {
            dialog_footer_buttons("dlg-drag-custom", c3f.clone(), icx)
        }))
        .on_close_handler(c3)
        .build(cx);

    row()
        .flex_wrap()
        .gap(10.0)
        .child(
            Button::new("Open a draggable Dialog")
                .key("dlg-drag-trigger-1")
                .plain(true)
                .on_press_handler(flag_setter(cx, KEY_DRAG_OPEN, true))
                .build(cx),
        )
        .child(
            Button::new("Open an overflow draggable Dialog")
                .key("dlg-drag-trigger-2")
                .plain(true)
                .on_press_handler(flag_setter(cx, KEY_DRAG_OVERFLOW_OPEN, true))
                .build(cx),
        )
        .child(
            Button::new("Open a custom dragging style Dialog")
                .key("dlg-drag-trigger-3")
                .plain(true)
                .on_press_handler(flag_setter(cx, KEY_DRAG_CUSTOM_OPEN, true))
                .build(cx),
        )
        .child(dlg1)
        .child(dlg2)
        .child(dlg3)
}

fn build_fullscreen(cx: &UiCtx) -> El {
    let open = flag_getter(cx, KEY_FULLSCREEN_OPEN);
    let close = flag_setter(cx, KEY_FULLSCREEN_OPEN, false);
    let close_footer = close.clone();

    let dlg = Dialog::new("dlg-fullscreen")
        .open(open)
        .title("Fullscreen Dialog")
        .fullscreen(true)
        .focus_return("dlg-fullscreen-trigger")
        .body("It's a fullscreen Dialog filling the entire viewport with zero border radius.")
        .footer(Slot::render(move |icx| {
            dialog_footer_buttons("dlg-fullscreen", close_footer.clone(), icx)
        }))
        .on_close_handler(close)
        .build(cx);

    row()
        .child(
            Button::new("Open the fullscreen Dialog")
                .key("dlg-fullscreen-trigger")
                .plain(true)
                .on_press_handler(flag_setter(cx, KEY_FULLSCREEN_OPEN, true))
                .build(cx),
        )
        .child(dlg)
}

fn build_modal(cx: &UiCtx) -> El {
    let open = flag_getter(cx, KEY_MODAL_OPEN);
    let bg_clicks = cx
        .store()
        .get_or_insert_with(cx.scope(), KEY_MODAL_BG_CLICKS, || 0usize);
    let close = flag_setter(cx, KEY_MODAL_OPEN, false);
    let close_footer = close.clone();
    let store_bg = cx.store().clone();
    let scope_bg = cx.scope().to_owned();

    let dlg = Dialog::new("dlg-non-modal")
        .open(open)
        .title("Non-modal Dialog")
        .modal(false)
        .modal_penetrable(true)
        .width(420)
        .focus_return("dlg-modal-trigger")
        .body("No scrim blocks pointer input — click the background button while this dialog is open.")
        .footer(Slot::render(move |icx| {
            dialog_footer_buttons("dlg-non-modal", close_footer.clone(), icx)
        }))
        .on_close_handler(close)
        .build(cx);

    row()
        .flex_wrap()
        .gap(10.0)
        .center_y()
        .child(
            Button::new("Open penetrable Dialog")
                .key("dlg-modal-trigger")
                .plain(true)
                .on_press_handler(flag_setter(cx, KEY_MODAL_OPEN, true))
                .build(cx),
        )
        .child(
            Button::new(format!("Background clicks: {bg_clicks}"))
                .key("dlg-modal-bg-btn")
                .success()
                .plain(true)
                .on_press_any(move |_| {
                    store_bg.update(&scope_bg, KEY_MODAL_BG_CLICKS, || 0usize, |c| *c += 1);
                })
                .build(cx),
        )
        .child(dlg)
}

fn build_events(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let store = cx.store();
    let scope = cx.scope();
    let state = store.get_or_insert_with(scope, KEY_EVENTS_STATE, EventsDemoState::default);

    let s_open = store.clone();
    let sc_open = scope.to_owned();
    let s_before = store.clone();
    let sc_before = scope.to_owned();
    let s_close = store.clone();
    let sc_close = scope.to_owned();
    let s_change = store.clone();
    let sc_change = scope.to_owned();
    let s_footer = store.clone();
    let sc_footer = scope.to_owned();
    let s_clear = store.clone();
    let sc_clear = scope.to_owned();

    let dlg = Dialog::new("dlg-events")
        .open(state.open)
        .title("Events Dialog")
        .width(460)
        .focus_return("dlg-events-trigger")
        .before_close_any(move |_| {
            s_before.update(&sc_before, KEY_EVENTS_STATE, EventsDemoState::default, |st| {
                st.log.push(String::from("before-close"));
            });
            true
        })
        .on_close_any(move |_| {
            s_close.update(&sc_close, KEY_EVENTS_STATE, EventsDemoState::default, |st| {
                st.open = false;
                st.log.push(String::from("close"));
            });
        })
        .on_open_change_any(move |next, _| {
            s_change.update(&sc_change, KEY_EVENTS_STATE, EventsDemoState::default, |st| {
                st.log.push(format!("open-change({next})"));
            });
        })
        .body("Check the event log after closing via Cancel, Confirm, close button, scrim, or Escape.")
        .footer(Slot::render(move |icx| {
            let sf = s_footer.clone();
            let scf = sc_footer.clone();
            let close_h = TxHandler::any(move |_| {
                sf.update(&scf, KEY_EVENTS_STATE, EventsDemoState::default, |st| {
                    st.open = false;
                    st.log.push(String::from("footer-close"));
                });
            });
            dialog_footer_buttons("dlg-events", close_h, icx)
        }))
        .build(cx);

    let log_text = if state.log.is_empty() {
        String::from("No events yet")
    } else {
        let start = state.log.len().saturating_sub(6);
        state.log[start..].join(" -> ")
    };

    col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    Button::new("Open the event Dialog")
                        .key("dlg-events-trigger")
                        .plain(true)
                        .on_press_any(move |_| {
                            s_open.update(&sc_open, KEY_EVENTS_STATE, EventsDemoState::default, |st| {
                                st.open = true;
                                st.log.push(String::from("open"));
                            });
                        })
                        .build(cx),
                )
                .child(
                    Button::new("Clear log")
                        .key("dlg-events-clear")
                        .size(ComponentSize::Small)
                        .on_press_any(move |_| {
                            s_clear.update(&sc_clear, KEY_EVENTS_STATE, EventsDemoState::default, |st| {
                                st.log.clear();
                            });
                        })
                        .build(cx),
                ),
        )
        .child(pill_badge(
            &log_text,
            theme.fill_color_light,
            theme.text_color_regular,
            Some(theme.border_color_lighter),
            cx,
        ))
        .child(dlg)
}

fn build_custom_animation(cx: &UiCtx) -> El {
    let store = cx.store();
    let scope = cx.scope();
    let state = store.get_or_insert_with(scope, KEY_ANIM_STATE, AnimDemoState::default);

    let s_motion = store.clone();
    let sc_motion = scope.to_owned();
    let s_instant = store.clone();
    let sc_instant = scope.to_owned();
    let s_close = store.clone();
    let sc_close = scope.to_owned();
    let s_footer = store.clone();
    let sc_footer = scope.to_owned();

    let scoped_cx = ConfigProvider::from_ctx(cx)
        .motion(state.motion_enabled)
        .apply_to_ctx(cx);
    let mode_lbl = state.mode_label;
    let dlg = Dialog::new("dlg-anim")
        .open(state.open)
        .title(format!("{mode_lbl} Dialog"))
        .width_pct(35.0)
        .focus_return("dlg-anim-smooth")
        .body(Slot::render(move |icx| {
            text(format!(
                "Active transition mode: {mode_lbl}. Respects ConfigProvider motion token."
            ))
            .font(icx.theme().font_base())
            .wrap()
        }))
        .footer(Slot::render(move |icx| {
            let sf = s_footer.clone();
            let scf = sc_footer.clone();
            let close_h = TxHandler::any(move |_| {
                sf.update(&scf, KEY_ANIM_STATE, AnimDemoState::default, |st| {
                    st.open = false;
                });
            });
            dialog_footer_buttons("dlg-anim", close_h, icx)
        }))
        .on_close_any(move |_| {
            s_close.update(&sc_close, KEY_ANIM_STATE, AnimDemoState::default, |st| {
                st.open = false;
            });
        })
        .build(&scoped_cx);

    row()
        .flex_wrap()
        .gap(10.0)
        .child(
            Button::new("Smooth Motion (Default)")
                .key("dlg-anim-smooth")
                .plain(true)
                .on_press_any(move |_| {
                    s_motion.set(
                        &sc_motion,
                        KEY_ANIM_STATE,
                        AnimDemoState {
                            open: true,
                            motion_enabled: true,
                            mode_label: "Default Motion",
                        },
                    );
                })
                .build(cx),
        )
        .child(
            Button::new("Reduced Motion (Instant)")
                .key("dlg-anim-instant")
                .plain(true)
                .on_press_any(move |_| {
                    s_instant.set(
                        &sc_instant,
                        KEY_ANIM_STATE,
                        AnimDemoState {
                            open: true,
                            motion_enabled: false,
                            mode_label: "Reduced Motion",
                        },
                    );
                })
                .build(cx),
        )
        .child(dlg)
}

const DIALOG_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "open", desc: "Visibility of Dialog (controlled; falls back to WidgetStore if omitted)", ty: "Option<bool>", default: "None" },
    ApiRow { name: "title", desc: "Header title text", ty: "Option<String>", default: "None" },
    ApiRow { name: "width", desc: "Width in px or percentage of viewport", ty: "DialogWidth", default: "Percent(50.0)" },
    ApiRow { name: "top", desc: "Top margin offset in vh or px", ty: "DialogTop", default: "Vh(15.0)" },
    ApiRow { name: "fullscreen", desc: "Fill entire viewport (0px radius, disables drag)", ty: "bool", default: "false" },
    ApiRow { name: "modal", desc: "Show backdrop scrim and trap focus", ty: "bool", default: "true" },
    ApiRow { name: "modal_penetrable", desc: "Allow background interaction when modal is false", ty: "bool", default: "false" },
    ApiRow { name: "close_on_click_modal", desc: "Close when clicking the backdrop scrim", ty: "bool", default: "true" },
    ApiRow { name: "close_on_press_escape", desc: "Close when pressing Escape", ty: "bool", default: "true" },
    ApiRow { name: "show_close", desc: "Show top-right close icon button", ty: "bool", default: "true" },
    ApiRow { name: "close_icon", desc: "Custom close button icon glyph", ty: "IconSource", default: "CLOSE" },
    ApiRow { name: "center", desc: "Center header and footer horizontally", ty: "bool", default: "false" },
    ApiRow { name: "align_center", desc: "Center dialog horizontally and vertically", ty: "bool", default: "false" },
    ApiRow { name: "draggable", desc: "Drag header 1:1 with Escape rollback", ty: "bool", default: "false" },
    ApiRow { name: "overflow", desc: "Allow draggable dialog outside viewport bounds", ty: "bool", default: "false" },
    ApiRow { name: "destroy_on_close", desc: "Reset transient drag state when closed", ty: "bool", default: "false" },
    ApiRow { name: "focus_return", desc: "Return focus to trigger key on close", ty: "Option<String>", default: "None" },
    ApiRow { name: "header / header_with_close", desc: "Custom header slot (optionally receiving close handler)", ty: "Slot / Fn", default: "None" },
    ApiRow { name: "body / footer", desc: "Body and footer content slots", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "before_close", desc: "Guard callback returning true to allow close", ty: "Fn -> bool", default: "None" },
    ApiRow { name: "on_close / on_open_change", desc: "Close and visibility-change callbacks", ty: "TxHandler / Fn", default: "—" },
];
