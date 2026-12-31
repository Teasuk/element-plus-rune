//! Interactive Element Plus `2.14.10` `MessageBox` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/message-box/{alert,confirm,prompt,centered-content,draggable,customization,customized-icon,distinguishable-close-cancel,use-html,use-vnode,use-vnode-with-action-handlers}.vue`.

use element_plus_rune::basic::{Button, ButtonType};
use element_plus_rune::feedback::message_box::{
    MessageBox, MessageBoxAction, MessageBoxPart,
};
use element_plus_rune::form::Switch;
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, TxHandler, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const DOC_SCOPE: &str = "ep-doc-message-box";
const DOC_KEY: &str = "state";

#[derive(Clone, Debug, PartialEq, Eq)]
struct MessageBoxDocState {
    active_demo: Option<String>,
    last_action: String,
    last_value: Option<String>,
    vnode_switch_checked: bool,
    action_force_mode: bool,
}

impl Default for MessageBoxDocState {
    fn default() -> Self {
        Self {
            active_demo: None,
            last_action: String::from("None"),
            last_value: None,
            vnode_switch_checked: false,
            action_force_mode: false,
        }
    }
}

fn read_state(cx: &UiCtx) -> MessageBoxDocState {
    cx.store()
        .get_or_insert_with(DOC_SCOPE, DOC_KEY, MessageBoxDocState::default)
}

fn open_handler(cx: &UiCtx, demo_id: &'static str) -> TxHandler {
    let store = cx.store().clone();
    TxHandler::any(move |tx| {
        store.update(DOC_SCOPE, DOC_KEY, MessageBoxDocState::default, |st| {
            st.active_demo = Some(demo_id.to_owned());
        });
        tx.animated();
    })
}

fn record_action(store: &WidgetStore, label: String, value: Option<String>) {
    store.update(DOC_SCOPE, DOC_KEY, MessageBoxDocState::default, |st| {
        st.active_demo = None;
        st.last_action = label;
        st.last_value = value;
    });
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let doc_state = read_state(cx);

    let subtitle = if is_zh {
        "模拟系统的消息提示框，完整对齐 Element Plus 2.14.10 的 Alert / Confirm / Prompt、居中布局、可拖拽（含 Escape 回滚）、自定义插槽与区分取消/关闭。"
    } else {
        "A modal dialog that emulates system alert, confirm, and prompt boxes, matching Element Plus 2.14.10 centered layout, dragging with Escape rollback, custom slots, and distinct cancel/close actions."
    };

    let status_bar = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "最近动作" } else { "Last action" },
                doc_state.last_action
            ),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ))
        .children(doc_state.last_value.as_ref().map(|val| {
            pill_badge(
                &format!(
                    "{}: {val}",
                    if is_zh { "输入值" } else { "Input value" }
                ),
                theme.success.light_9,
                theme.success.base,
                Some(theme.success.light_5),
                cx,
            )
        }));

    col()
        .key("ep-doc-message-box")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(status_bar)
        .child(demo_card(
            "mb-demo-alert",
            if is_zh { "消息提示 (alert)" } else { "Alert" },
            "Single-button alert dialog ignoring Escape and backdrop click by default.",
            build_alert(&doc_state, cx),
            cx,
        ))
        .child(demo_card(
            "mb-demo-confirm",
            if is_zh { "确认消息 (confirm)" } else { "Confirm" },
            "Warning confirmation dialog with OK / Cancel buttons, Escape, and backdrop dismissal.",
            build_confirm(&doc_state, cx),
            cx,
        ))
        .child(demo_card(
            "mb-demo-prompt",
            if is_zh { "提交内容 (prompt)" } else { "Prompt" },
            "Input dialog validating an email address before confirming and returning the entered text.",
            build_prompt(&doc_state, cx),
            cx,
        ))
        .child(demo_card(
            "mb-demo-center",
            if is_zh { "居中布局 (center)" } else { "Centered content" },
            "Centered header with inline status icon, centered message body, and centered footer buttons.",
            build_center(&doc_state, cx),
            cx,
        ))
        .child(demo_card(
            "mb-demo-draggable",
            if is_zh { "可拖拽 (draggable)" } else { "Draggable" },
            "Drag dialogs by their header; supports viewport clamping, overflow mode, and Escape rollback.",
            build_draggable(&doc_state, cx),
            cx,
        ))
        .child(demo_card(
            "mb-demo-customized",
            if is_zh { "自定义与区分取消关闭 (customized)" } else { "Customized & distinguish cancel/close" },
            "Rich Slot content, custom Delete icon, round buttons, and distinct Cancel vs Close actions.",
            build_customized(&doc_state, cx),
            cx,
        ))
        .child(demo_card(
            "mb-demo-customized-icon",
            if is_zh { "自定义图标 (customized-icon)" } else { "Customized icon" },
            "Replace the default status icon with a custom Delete icon while retaining warning color semantics.",
            build_customized_icon(&doc_state, cx),
            cx,
        ))
        .child(demo_card(
            "mb-demo-distinguishable-close-cancel",
            if is_zh { "区分取消与关闭 (distinguishable-close-cancel)" } else { "Distinguish cancel and close" },
            "Enable distinguish_cancel_and_close to separate Cancel button clicks from X / backdrop / Escape dismissal.",
            build_distinguishable_close_cancel(&doc_state, cx),
            cx,
        ))
        .child(demo_card(
            "mb-demo-use-html",
            if is_zh { "使用 HTML 片段 (use-html)" } else { "Use HTML String" },
            "Parse a safe HTML subset (strong/b, i/em, span color, p, br) while stripping unknown tags and scripts.",
            build_use_html(&doc_state, cx),
            cx,
        ))
        .child(demo_card(
            "mb-demo-use-vnode",
            if is_zh { "使用 VNode (use-vnode)" } else { "Use VNode" },
            "Render static custom El trees via message_el and reactive interactive controls via body_builder.",
            build_use_vnode(&doc_state, cx),
            cx,
        ))
        .child(demo_card(
            "mb-demo-use-vnode-with-action-handlers",
            if is_zh { "带动作回调的 VNode (use-vnode-with-action-handlers)" } else { "Use VNode with action handlers" },
            "Custom interactive body receiving confirm, cancel, and close action handlers alongside a live Switch toggle.",
            build_use_vnode_with_action_handlers(&doc_state, cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "MessageBox 属性" } else { "MessageBox Attributes" },
            MESSAGE_BOX_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    let doc_state = read_state(cx);
    Some(match demo_id {
        "alert" => build_alert(&doc_state, cx),
        "confirm" => build_confirm(&doc_state, cx),
        "prompt" => build_prompt(&doc_state, cx),
        "center" => build_center(&doc_state, cx),
        "draggable" => build_draggable(&doc_state, cx),
        "customized" => build_customized(&doc_state, cx),
        "customized-icon" => build_customized_icon(&doc_state, cx),
        "distinguishable-close-cancel" => build_distinguishable_close_cancel(&doc_state, cx),
        "use-html" => build_use_html(&doc_state, cx),
        "use-vnode" => build_use_vnode(&doc_state, cx),
        "use-vnode-with-action-handlers" => build_use_vnode_with_action_handlers(&doc_state, cx),
        _ => return None,
    })
}

fn build_alert(st: &MessageBoxDocState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let is_open = st.active_demo.as_deref() == Some("alert");
    let store = cx.store().clone();
    let store_ok = store.clone();

    row()
        .w_full()
        .flex_wrap()
        .gap(10.0)
        .child(
            Button::new(if is_zh {
                "点击打开 Alert"
            } else {
                "Click to open the Message Box"
            })
            .key("mb-btn-alert")
            .plain(true)
            .on_press_handler(open_handler(cx, "alert"))
            .build(cx),
        )
        .child(
            MessageBox::alert(if is_zh {
                "这是一段内容"
            } else {
                "This is a message"
            })
            .key("mb-modal-alert")
            .title(if is_zh { "标题名称" } else { "Title" })
            .open(is_open)
            .focus_return("mb-btn-alert")
            .on_confirm_any(move |_| {
                record_action(&store_ok, String::from("alert: confirm"), None);
            })
            .on_cancel_any(move |_| {
                record_action(&store, String::from("alert: close"), None);
            })
            .build(cx),
        )
}

fn build_confirm(st: &MessageBoxDocState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let is_open = st.active_demo.as_deref() == Some("confirm");
    let store = cx.store().clone();
    let store_c = store.clone();

    row()
        .w_full()
        .flex_wrap()
        .gap(10.0)
        .child(
            Button::new(if is_zh {
                "点击打开 Confirm"
            } else {
                "Click to open the Message Box"
            })
            .key("mb-btn-confirm")
            .plain(true)
            .on_press_handler(open_handler(cx, "confirm"))
            .build(cx),
        )
        .child(
            MessageBox::confirm(if is_zh {
                "此操作将永久删除该文件，是否继续？"
            } else {
                "proxy will permanently delete the file. Continue?"
            })
            .key("mb-modal-confirm")
            .title(if is_zh { "警告" } else { "Warning" })
            .warning()
            .open(is_open)
            .focus_return("mb-btn-confirm")
            .on_confirm_any(move |_| {
                record_action(&store_c, String::from("confirm: Delete completed"), None);
            })
            .on_cancel_any(move |_| {
                record_action(&store, String::from("confirm: Delete canceled"), None);
            })
            .build(cx),
        )
}

fn is_valid_email(value: &str) -> bool {
    let trimmed = value.trim();
    if let Some((local, domain)) = trimmed.split_once('@') {
        !local.is_empty()
            && !domain.is_empty()
            && !domain.contains('@')
            && !domain.contains(' ')
            && domain.contains('.')
            && !domain.starts_with('.')
            && !domain.ends_with('.')
    } else {
        false
    }
}

fn build_prompt(st: &MessageBoxDocState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let is_open = st.active_demo.as_deref() == Some("prompt");
    let store = cx.store().clone();
    let store_cancel = store.clone();

    row()
        .w_full()
        .flex_wrap()
        .gap(10.0)
        .child(
            Button::new(if is_zh {
                "点击打开 Prompt"
            } else {
                "Click to open Message Box"
            })
            .key("mb-btn-prompt")
            .plain(true)
            .on_press_handler(open_handler(cx, "prompt"))
            .build(cx),
        )
        .child(
            MessageBox::prompt(if is_zh {
                "请输入您的邮箱"
            } else {
                "Please input your e-mail"
            })
            .key("mb-modal-prompt")
            .title(if is_zh { "提示" } else { "Tip" })
            .open(is_open)
            .input_placeholder("name@example.com")
            .input_validator(move |v| {
                if is_valid_email(v) {
                    Ok(())
                } else {
                    Err(if is_zh {
                        String::from("邮箱格式不正确")
                    } else {
                        String::from("Invalid Email")
                    })
                }
            })
            .focus_return("mb-btn-prompt")
            .on_confirm_value_any(move |val, _| {
                record_action(
                    &store,
                    String::from("prompt: submitted"),
                    Some(val.to_owned()),
                );
            })
            .on_cancel_any(move |_| {
                record_action(&store_cancel, String::from("prompt: Input canceled"), None);
            })
            .build(cx),
        )
}

fn build_center(st: &MessageBoxDocState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let is_open = st.active_demo.as_deref() == Some("center");
    let store = cx.store().clone();
    let store_cancel = store.clone();

    row()
        .w_full()
        .flex_wrap()
        .gap(10.0)
        .child(
            Button::new(if is_zh {
                "打开居中布局"
            } else {
                "Click to open Message Box"
            })
            .key("mb-btn-center")
            .plain(true)
            .on_press_handler(open_handler(cx, "center"))
            .build(cx),
        )
        .child(
            MessageBox::confirm(if is_zh {
                "此操作将永久删除该文件，是否继续？"
            } else {
                "proxy will permanently delete the file. Continue?"
            })
            .key("mb-modal-center")
            .title(if is_zh { "警告" } else { "Warning" })
            .warning()
            .center(true)
            .open(is_open)
            .focus_return("mb-btn-center")
            .on_confirm_any(move |_| {
                record_action(&store, String::from("center: confirm"), None);
            })
            .on_cancel_any(move |_| {
                record_action(&store_cancel, String::from("center: cancel"), None);
            })
            .build(cx),
        )
}

fn build_draggable(st: &MessageBoxDocState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let drag_open = st.active_demo.as_deref() == Some("drag-clamped");
    let overflow_open = st.active_demo.as_deref() == Some("drag-overflow");
    let custom_open = st.active_demo.as_deref() == Some("drag-styled");

    let s1 = cx.store().clone();
    let s2 = cx.store().clone();
    let s3 = cx.store().clone();

    row()
        .w_full()
        .flex_wrap()
        .gap(10.0)
        .child(
            Button::new(if is_zh {
                "打开可拖拽弹窗"
            } else {
                "Open a draggable Message Box"
            })
            .key("mb-btn-drag")
            .plain(true)
            .on_press_handler(open_handler(cx, "drag-clamped"))
            .build(cx),
        )
        .child(
            Button::new(if is_zh {
                "可溢出视口拖拽"
            } else {
                "Open an overflow draggable Message Box"
            })
            .key("mb-btn-drag-overflow")
            .plain(true)
            .on_press_handler(open_handler(cx, "drag-overflow"))
            .build(cx),
        )
        .child(
            Button::new(if is_zh {
                "自定义拖拽样式"
            } else {
                "Open a custom dragging style Message Box"
            })
            .key("mb-btn-drag-styled")
            .plain(true)
            .on_press_handler(open_handler(cx, "drag-styled"))
            .build(cx),
        )
        .child(
            MessageBox::confirm(if is_zh {
                "按住标题栏拖拽；按 Escape 可回滚本次拖拽。"
            } else {
                "proxy will permanently delete the file. Continue?"
            })
            .key("mb-modal-drag")
            .title(if is_zh { "警告" } else { "Warning" })
            .warning()
            .draggable(true)
            .open(drag_open)
            .focus_return("mb-btn-drag")
            .on_action_any(move |act, _| {
                record_action(&s1, format!("draggable: {act:?}"), None);
            })
            .build(cx),
        )
        .child(
            MessageBox::confirm(if is_zh {
                "该弹窗允许拖出视口边界。"
            } else {
                "This draggable box may overflow viewport bounds."
            })
            .key("mb-modal-drag-overflow")
            .title(if is_zh { "溢出拖拽" } else { "Overflow Draggable" })
            .warning()
            .draggable(true)
            .overflow(true)
            .open(overflow_open)
            .focus_return("mb-btn-drag-overflow")
            .on_action_any(move |act, _| {
                record_action(&s2, format!("overflow drag: {act:?}"), None);
            })
            .build(cx),
        )
        .child(
            MessageBox::confirm(if is_zh {
                "演示自定义边框与标题样式的拖拽弹窗。"
            } else {
                "This message box has custom styles via PartModifiers."
            })
            .key("mb-modal-drag-styled")
            .title(if is_zh {
                "自定义拖拽样式"
            } else {
                "Custom Dragging Style"
            })
            .info()
            .draggable(true)
            .open(custom_open)
            .focus_return("mb-btn-drag-styled")
            .map_part(MessageBoxPart::Root, |node, theme| {
                node.border(2.0, theme.primary.base)
            })
            .on_action_any(move |act, _| {
                record_action(&s3, format!("styled drag: {act:?}"), None);
            })
            .build(cx),
        )
}

fn build_customized(st: &MessageBoxDocState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let custom_open = st.active_demo.as_deref() == Some("custom-slot");
    let icon_open = st.active_demo.as_deref() == Some("custom-icon");
    let distinguish_open = st.active_demo.as_deref() == Some("distinguish");

    let s1 = cx.store().clone();
    let s2 = cx.store().clone();
    let s3 = cx.store().clone();

    row()
        .w_full()
        .flex_wrap()
        .gap(10.0)
        .child(
            Button::new(if is_zh {
                "自定义 Slot 与圆角按钮"
            } else {
                "Custom Slot & Round Buttons"
            })
            .key("mb-btn-custom-slot")
            .plain(true)
            .on_press_handler(open_handler(cx, "custom-slot"))
            .build(cx),
        )
        .child(
            Button::new(if is_zh {
                "自定义图标"
            } else {
                "Customized Icon"
            })
            .key("mb-btn-custom-icon")
            .plain(true)
            .on_press_handler(open_handler(cx, "custom-icon"))
            .build(cx),
        )
        .child(
            Button::new(if is_zh {
                "区分取消与关闭"
            } else {
                "Distinguish Cancel & Close"
            })
            .key("mb-btn-distinguish")
            .plain(true)
            .on_press_handler(open_handler(cx, "distinguish"))
            .build(cx),
        )
        .child(
            MessageBox::confirm(Slot::render(|c| {
                let t = c.theme();
                row()
                    .gap(4.0)
                    .flex_wrap()
                    .center_y()
                    .child(
                        text("Message can be ")
                            .font(t.font_base())
                            .color(t.text_color_regular),
                    )
                    .child(
                        text("custom Slot content")
                            .font(t.font_strong())
                            .color(t.success.base),
                    )
            }))
            .key("mb-modal-custom-slot")
            .title(if is_zh { "自定义消息" } else { "Message" })
            .round_button(true)
            .open(custom_open)
            .focus_return("mb-btn-custom-slot")
            .on_action_any(move |act, _| {
                record_action(&s1, format!("custom slot: {act:?}"), None);
            })
            .build(cx),
        )
        .child(
            MessageBox::confirm(if is_zh {
                "将使用自定义 Delete 图标永久删除文件，是否继续？"
            } else {
                "It will permanently delete the file. Continue?"
            })
            .key("mb-modal-custom-icon")
            .title(if is_zh { "警告" } else { "Warning" })
            .warning()
            .icon(&icons::DELETE)
            .open(icon_open)
            .focus_return("mb-btn-custom-icon")
            .on_action_any(move |act, _| {
                record_action(&s2, format!("custom icon: {act:?}"), None);
            })
            .build(cx),
        )
        .child(
            MessageBox::confirm(if is_zh {
                "检测到未保存的修改，离开页面前是否保存？"
            } else {
                "You have unsaved changes, save and proceed?"
            })
            .key("mb-modal-distinguish")
            .title(if is_zh { "确认" } else { "Confirm" })
            .confirm_button_text(if is_zh { "保存" } else { "Save" })
            .cancel_button_text(if is_zh {
                "放弃修改"
            } else {
                "Discard Changes"
            })
            .distinguish_cancel_and_close(true)
            .open(distinguish_open)
            .focus_return("mb-btn-distinguish")
            .on_action_any(move |act, _| {
                let msg = match act {
                    MessageBoxAction::Confirm => "distinguish: Changes saved",
                    MessageBoxAction::Cancel => "distinguish: Changes discarded",
                    MessageBoxAction::Close => "distinguish: Stay on current page",
                };
                record_action(&s3, String::from(msg), None);
            })
            .build(cx),
        )
}

fn build_customized_icon(st: &MessageBoxDocState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let is_open = st.active_demo.as_deref() == Some("customized-icon");
    let store = cx.store().clone();

    row()
        .w_full()
        .flex_wrap()
        .gap(10.0)
        .child(
            Button::new(if is_zh {
                "点击打开自定义图标弹窗"
            } else {
                "Click to open Message Box"
            })
            .key("mb-btn-customized-icon")
            .plain(true)
            .on_press_handler(open_handler(cx, "customized-icon"))
            .build(cx),
        )
        .child(
            MessageBox::confirm(if is_zh {
                "此操作将永久删除该文件，是否继续？"
            } else {
                "It will permanently delete the file. Continue?"
            })
            .key("mb-modal-customized-icon")
            .title(if is_zh { "警告" } else { "Warning" })
            .confirm_button_text(if is_zh { "确定" } else { "OK" })
            .cancel_button_text(if is_zh { "取消" } else { "Cancel" })
            .warning()
            .icon(&icons::DELETE)
            .open(is_open)
            .focus_return("mb-btn-customized-icon")
            .on_action_any(move |act, _| {
                let msg = match act {
                    MessageBoxAction::Confirm => "customized-icon: Delete completed",
                    MessageBoxAction::Cancel | MessageBoxAction::Close => {
                        "customized-icon: Delete canceled"
                    }
                };
                record_action(&store, String::from(msg), None);
            })
            .build(cx),
        )
}

fn build_distinguishable_close_cancel(st: &MessageBoxDocState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let is_open = st.active_demo.as_deref() == Some("distinguishable-close-cancel");
    let store = cx.store().clone();

    row()
        .w_full()
        .flex_wrap()
        .gap(10.0)
        .child(
            Button::new(if is_zh {
                "点击打开区分取消与关闭弹窗"
            } else {
                "Click to open Message Box"
            })
            .key("mb-btn-distinguishable-close-cancel")
            .plain(true)
            .on_press_handler(open_handler(cx, "distinguishable-close-cancel"))
            .build(cx),
        )
        .child(
            MessageBox::confirm(if is_zh {
                "检测到未保存的修改，离开页面前是否保存？"
            } else {
                "You have unsaved changes, save and proceed?"
            })
            .key("mb-modal-distinguishable-close-cancel")
            .title(if is_zh { "确认" } else { "Confirm" })
            .confirm_button_text(if is_zh { "保存" } else { "Save" })
            .cancel_button_text(if is_zh {
                "放弃修改"
            } else {
                "Discard Changes"
            })
            .distinguish_cancel_and_close(true)
            .open(is_open)
            .focus_return("mb-btn-distinguishable-close-cancel")
            .on_action_any(move |act, _| {
                let msg = match act {
                    MessageBoxAction::Confirm => {
                        "distinguishable: Changes saved. Proceeding to a new route."
                    }
                    MessageBoxAction::Cancel => {
                        "distinguishable: Changes discarded. Proceeding to a new route."
                    }
                    MessageBoxAction::Close => "distinguishable: Stay in the current route",
                };
                record_action(&store, String::from(msg), None);
            })
            .build(cx),
        )
}

fn build_use_html(st: &MessageBoxDocState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let is_open = st.active_demo.as_deref() == Some("use-html");
    let store = cx.store().clone();

    row()
        .w_full()
        .flex_wrap()
        .gap(10.0)
        .child(
            Button::new(if is_zh {
                "点击打开 HTML 片段弹窗"
            } else {
                "Click to open Message Box"
            })
            .key("mb-btn-use-html")
            .plain(true)
            .on_press_handler(open_handler(cx, "use-html"))
            .build(cx),
        )
        .child(
            MessageBox::alert("<strong>proxy is <i>HTML</i> string</strong>")
                .key("mb-modal-use-html")
                .title(if is_zh { "HTML 片段" } else { "HTML String" })
                .dangerously_use_html_string(true)
                .open(is_open)
                .focus_return("mb-btn-use-html")
                .on_action_any(move |act, _| {
                    record_action(&store, format!("use-html: {act:?}"), None);
                })
                .build(cx),
        )
}

fn build_use_vnode(st: &MessageBoxDocState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let common_open = st.active_demo.as_deref() == Some("use-vnode-common");
    let dynamic_open = st.active_demo.as_deref() == Some("use-vnode-dynamic");
    let switch_checked = st.vnode_switch_checked;

    let store_common = cx.store().clone();
    let store_dyn = cx.store().clone();
    let store_sw = cx.store().clone();
    let t = cx.theme();

    let common_el = row()
        .flex_wrap()
        .center_y()
        .child(
            text("Message can be ")
                .font(t.font_base())
                .color(t.text_color_regular),
        )
        .child(
            text("VNode")
                .font(t.font_base().italic())
                .color(hex(0x008080)),
        );

    row()
        .w_full()
        .flex_wrap()
        .gap(10.0)
        .child(
            Button::new(if is_zh { "普通 VNode" } else { "Common VNode" })
                .key("mb-btn-vnode-common")
                .plain(true)
                .on_press_handler(open_handler(cx, "use-vnode-common"))
                .build(cx),
        )
        .child(
            Button::new(if is_zh { "动态属性" } else { "Dynamic props" })
                .key("mb-btn-vnode-dynamic")
                .plain(true)
                .on_press_handler(open_handler(cx, "use-vnode-dynamic"))
                .build(cx),
        )
        .child(
            MessageBox::alert("")
                .key("mb-modal-vnode-common")
                .title(if is_zh { "消息" } else { "Message" })
                .message_el(common_el)
                .open(common_open)
                .focus_return("mb-btn-vnode-common")
                .on_action_any(move |act, _| {
                    record_action(&store_common, format!("use-vnode common: {act:?}"), None);
                })
                .build(cx),
        )
        .child(
            MessageBox::alert("")
                .key("mb-modal-vnode-dynamic")
                .title(if is_zh { "消息" } else { "Message" })
                .body_builder(move |c| {
                    let s_sw = store_sw.clone();
                    let ct = c.theme();
                    row()
                        .gap(12.0)
                        .center_y()
                        .child(
                            Switch::new()
                                .key("mb-vnode-switch")
                                .checked(switch_checked)
                                .on_change_handler(move |val, tx| {
                                    let next = val.as_bool().unwrap_or(false);
                                    s_sw.update(
                                        DOC_SCOPE,
                                        DOC_KEY,
                                        MessageBoxDocState::default,
                                        |doc| {
                                            doc.vnode_switch_checked = next;
                                        },
                                    );
                                    tx.animated();
                                })
                                .build(c),
                        )
                        .child(
                            text(if switch_checked {
                                if is_zh { "开关状态：开启" } else { "Switch: ON" }
                            } else if is_zh {
                                "开关状态：关闭"
                            } else {
                                "Switch: OFF"
                            })
                            .font(ct.font_base())
                            .color(ct.text_color_regular),
                        )
                })
                .open(dynamic_open)
                .focus_return("mb-btn-vnode-dynamic")
                .on_action_any(move |act, _| {
                    let checked = store_dyn
                        .get_or_insert_with(DOC_SCOPE, DOC_KEY, MessageBoxDocState::default)
                        .vnode_switch_checked;
                    record_action(
                        &store_dyn,
                        format!("use-vnode dynamic: {act:?} (switch={checked})"),
                        None,
                    );
                })
                .build(cx),
        )
}

fn build_use_vnode_with_action_handlers(st: &MessageBoxDocState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let is_open = st.active_demo.as_deref() == Some("use-vnode-with-action-handlers");
    let force_mode = st.action_force_mode;

    let store_sw = cx.store().clone();
    let store_act = cx.store().clone();

    row()
        .w_full()
        .flex_wrap()
        .gap(10.0)
        .child(
            Button::new(if is_zh {
                "点击打开带动作回调的 VNode 弹窗"
            } else {
                "Click to open Message Box"
            })
            .key("mb-btn-vnode-actions")
            .plain(true)
            .on_press_handler(open_handler(cx, "use-vnode-with-action-handlers"))
            .build(cx),
        )
        .child(
            MessageBox::confirm("")
                .key("mb-modal-vnode-actions")
                .title(if is_zh { "消息" } else { "Message" })
                .show_confirm_button(false)
                .show_cancel_button(false)
                .distinguish_cancel_and_close(true)
                .open(is_open)
                .focus_return("mb-btn-vnode-actions")
                .message_with_actions(move |c, actions| {
                    let ct = c.theme();
                    let s_sw = store_sw.clone();
                    col()
                        .w_full()
                        .gap(10.0)
                        .child(
                            text(if is_zh {
                                "使用自定义按钮与 MessageBox 动作回调"
                            } else {
                                "Custom buttons with MessageBox action handlers"
                            })
                            .font(ct.font_base())
                            .color(ct.text_color_regular)
                            .wrap(),
                        )
                        .child(
                            row()
                                .gap(10.0)
                                .center_y()
                                .child(
                                    Switch::new()
                                        .key("mb-vnode-actions-switch")
                                        .checked(force_mode)
                                        .on_change_handler(move |val, tx| {
                                            let next = val.as_bool().unwrap_or(false);
                                            s_sw.update(
                                                DOC_SCOPE,
                                                DOC_KEY,
                                                MessageBoxDocState::default,
                                                |doc| {
                                                    doc.action_force_mode = next;
                                                },
                                            );
                                            tx.animated();
                                        })
                                        .build(c),
                                )
                                .child(
                                    text(if is_zh {
                                        if force_mode {
                                            "强制执行：已开启"
                                        } else {
                                            "强制执行：未开启"
                                        }
                                    } else if force_mode {
                                        "Force option: ON"
                                    } else {
                                        "Force option: OFF"
                                    })
                                    .font(ct.font_sm())
                                    .color(ct.text_color_secondary),
                                ),
                        )
                        .child(
                            row()
                                .flex_wrap()
                                .gap(8.0)
                                .child(
                                    Button::new(if is_zh { "确认" } else { "Resolve" })
                                        .key("mb-vnode-actions-resolve")
                                        .button_type(ButtonType::Primary)
                                        .on_press_handler(actions.confirm)
                                        .build(c),
                                )
                                .child(
                                    Button::new(if is_zh { "拒绝" } else { "Reject" })
                                        .key("mb-vnode-actions-reject")
                                        .button_type(ButtonType::Danger)
                                        .on_press_handler(actions.cancel)
                                        .build(c),
                                )
                                .child(
                                    Button::new(if is_zh { "关闭" } else { "Close" })
                                        .key("mb-vnode-actions-close")
                                        .on_press_handler(actions.close)
                                        .build(c),
                                ),
                        )
                })
                .on_action_any(move |act, _| {
                    let force = store_act
                        .get_or_insert_with(DOC_SCOPE, DOC_KEY, MessageBoxDocState::default)
                        .action_force_mode;
                    let msg = match act {
                        MessageBoxAction::Confirm => {
                            format!("resolved: confirm (force={force})")
                        }
                        MessageBoxAction::Cancel => {
                            format!("rejected: cancel (force={force})")
                        }
                        MessageBoxAction::Close => {
                            format!("rejected: close (force={force})")
                        }
                    };
                    record_action(&store_act, msg, None);
                })
                .build(cx),
        )
}

const MESSAGE_BOX_API_ROWS: &[ApiRow] = &[
    ApiRow {
        name: "mode",
        desc: "Dialog preset (Alert, Confirm, or Prompt).",
        ty: "MessageBoxMode",
        default: "Alert",
    },
    ApiRow {
        name: "message_type",
        desc: "Semantic status icon type.",
        ty: "MessageBoxType",
        default: "None",
    },
    ApiRow {
        name: "open",
        desc: "Controlled visibility; falls back to WidgetStore when omitted.",
        ty: "Option<bool>",
        default: "None",
    },
    ApiRow {
        name: "title",
        desc: "Dialog title text (defaults lazily to locale messagebox.title).",
        ty: "Option<String>",
        default: "locale",
    },
    ApiRow {
        name: "message",
        desc: "Dialog body text or custom Slot renderer.",
        ty: "impl Into<Slot>",
        default: "—",
    },
    ApiRow {
        name: "message_el",
        desc: "Pre-built custom El body content (use-vnode).",
        ty: "El",
        default: "—",
    },
    ApiRow {
        name: "body_builder",
        desc: "Dynamic body renderer closure receiving &UiCtx.",
        ty: "Fn(&UiCtx) -> El",
        default: "—",
    },
    ApiRow {
        name: "message_with_actions",
        desc: "Custom body renderer receiving MessageBoxActionHandlers (confirm, cancel, close).",
        ty: "Fn(&UiCtx, MessageBoxActionHandlers) -> El",
        default: "—",
    },
    ApiRow {
        name: "dangerously_use_html_string",
        desc: "Parse safe HTML subset (strong/b, i/em, span color, p, br); strips unknown tags and scripts.",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "icon",
        desc: "Custom status icon replacing the default message_type icon.",
        ty: "impl Into<IconSource>",
        default: "None",
    },
    ApiRow {
        name: "confirm_button_text",
        desc: "Confirm button copy (lazy locale default).",
        ty: "Option<String>",
        default: "locale",
    },
    ApiRow {
        name: "cancel_button_text",
        desc: "Cancel button copy (lazy locale default).",
        ty: "Option<String>",
        default: "locale",
    },
    ApiRow {
        name: "show_cancel_button",
        desc: "Whether to show the cancel button.",
        ty: "bool",
        default: "false (Alert) / true",
    },
    ApiRow {
        name: "show_close",
        desc: "Whether to show the top-right close button.",
        ty: "bool",
        default: "true",
    },
    ApiRow {
        name: "distinguish_cancel_and_close",
        desc: "Emit MessageBoxAction::Close separately from Cancel.",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "center",
        desc: "Center title, status icon, body text, and footer buttons.",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "round_button",
        desc: "Render confirm and cancel buttons with pill rounding.",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "draggable",
        desc: "Drag dialog via header with Phase::Down snapshot and Escape rollback.",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "overflow",
        desc: "Allow a draggable dialog to move beyond viewport bounds.",
        ty: "bool",
        default: "false",
    },
    ApiRow {
        name: "input_placeholder",
        desc: "Placeholder copy for Prompt mode input field.",
        ty: "Option<String>",
        default: "None",
    },
    ApiRow {
        name: "input_validator",
        desc: "Validation closure returning Ok(()) or Err(message) for Prompt confirm.",
        ty: "Fn(&str) -> Result<(), String>",
        default: "None",
    },
    ApiRow {
        name: "focus_return",
        desc: "Trigger key receiving focus when the dialog closes.",
        ty: "Option<String>",
        default: "None",
    },
    ApiRow {
        name: "parts",
        desc: "Custom modifiers for Root, Overlay, Header, Title, CloseButton, Content, Input, ErrorMessage, Footer.",
        ty: "PartModifiers<MessageBoxPart>",
        default: "default",
    },
];
