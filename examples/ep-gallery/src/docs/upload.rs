//! Interactive Element Plus `2.14.10` `Upload` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/upload/{basic,limit-cover,avatar,photo-wall,custom-thumbnail,file-list-with-thumbnail,file-list,drag-and-drop,manual,directory}.vue`.

use std::rc::Rc;

use element_plus_rune::basic::{Button, ButtonType};
use element_plus_rune::feedback::{Dialog, MessageController, MessageItem};
use element_plus_rune::form::upload::{
    Upload, UploadController, UploadFile, UploadListType, UploadStatus,
};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{Color, Cursor, El, Tx, TxHandler, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const PREVIEW_KEY: &str = "upload-doc-preview";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct PreviewModalState {
    open: bool,
    title: String,
    subtitle: String,
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let msg_ctrl = MessageController::for_ctx(cx);
    msg_ctrl.emit_all(cx);

    let subtitle = if is_zh {
        "通过点击或者拖拽上传文件。全部文件选择与拖放能力均通过纯 Rust `cx.host()` 抽象驱动，无阻塞系统弹窗依赖。"
    } else {
        "Upload files by clicking or dragging and dropping. All file picking and drop hooks route cleanly through `cx.host()` with zero blocking OS dialog crates."
    };

    render_preview_dialog(cx);

    col()
        .key("ep-doc-upload")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "upload-demo-basic",
            if is_zh { "基础用法 (basic)" } else { "Basic usage" },
            "Multiple file selection with `limit(3)`, `on_exceed` warning toast, and remove/preview hooks.",
            build_basic(&msg_ctrl, cx),
            cx,
        ))
        .child(demo_card(
            "upload-demo-limit-cover",
            if is_zh { "覆盖前一个文件 (limit-cover)" } else { "Limit cover" },
            "Set `limit(1)` and clear/replace the previous file inside `on_exceed`.",
            build_limit_cover(&msg_ctrl, cx),
            cx,
        ))
        .child(demo_card(
            "upload-demo-avatar",
            if is_zh { "用户头像上传 (avatar)" } else { "User avatar" },
            "Single-image square slot (`show_file_list(false)`) restricting uploads via `accept` and `before_upload`.",
            build_avatar(&msg_ctrl, cx),
            cx,
        ))
        .child(demo_card(
            "upload-demo-photo-wall",
            if is_zh { "照片墙 (photo-wall)" } else { "Photo Wall" },
            "Use `UploadListType::PictureCard` for 148×148 thumbnail cards with hover preview/delete actions.",
            build_photo_wall(cx),
            cx,
        ))
        .child(demo_card(
            "upload-demo-custom-thumbnail",
            if is_zh { "自定义缩略图 (custom-thumbnail)" } else { "Custom thumbnail" },
            "Override `#file` via `file_renderer` to customize card actions (preview, download, delete).",
            build_custom_thumbnail(&msg_ctrl, cx),
            cx,
        ))
        .child(demo_card(
            "upload-demo-file-list-with-thumbnail",
            if is_zh { "图片列表缩略图 (file-list-with-thumbnail)" } else { "FileList with thumbnail" },
            "Use `UploadListType::Picture` for bordered rows featuring 70×70 preview thumbnails and corner success badges.",
            build_file_list_with_thumbnail(cx),
            cx,
        ))
        .child(demo_card(
            "upload-demo-file-list",
            if is_zh { "上传文件列表控制 (file-list)" } else { "File list control" },
            "Trim the list inside `on_change` so only the latest 3 files are kept.",
            build_file_list_control(cx),
            cx,
        ))
        .child(demo_card(
            "upload-demo-drag-and-drop",
            if is_zh { "拖拽上传 (drag-and-drop)" } else { "Drag to upload" },
            "Drag files into the dashed dropzone or click to pick via `cx.host()`.",
            build_drag_and_drop(cx),
            cx,
        ))
        .child(demo_card(
            "upload-demo-manual",
            if is_zh { "手动上传 (manual)" } else { "Manual upload" },
            "Disable `auto_upload` so picked files stay `Ready` until `UploadController::submit()` is invoked.",
            build_manual(&msg_ctrl, cx),
            cx,
        ))
        .child(demo_card(
            "upload-demo-directory",
            if is_zh { "文件夹上传 (directory)" } else { "Directory upload" },
            "Enable `directory(true)` with `drag(true)` to select folders through `cx.host().pick_folder`.",
            build_directory(cx),
            cx,
        ))
        .child(api_table(
            if is_zh { "Upload 属性" } else { "Upload Attributes" },
            UPLOAD_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    let msg_ctrl = MessageController::for_ctx(cx);
    msg_ctrl.emit_all(cx);
    render_preview_dialog(cx);
    Some(match demo_id {
        "basic" => build_basic(&msg_ctrl, cx),
        "limit-cover" => build_limit_cover(&msg_ctrl, cx),
        "avatar" => build_avatar(&msg_ctrl, cx),
        "photo-wall" => build_photo_wall(cx),
        "custom-thumbnail" => build_custom_thumbnail(&msg_ctrl, cx),
        "file-list-with-thumbnail" => build_file_list_with_thumbnail(cx),
        "file-list" => build_file_list_control(cx),
        "drag-and-drop" => build_drag_and_drop(cx),
        "manual" => build_manual(&msg_ctrl, cx),
        "directory" => build_directory(cx),
        _ => return None,
    })
}

fn open_preview(store: &WidgetStore, scope: &str, title: String, subtitle: String) {
    store.set(
        scope,
        PREVIEW_KEY,
        PreviewModalState {
            open: true,
            title,
            subtitle,
        },
    );
}

fn primary_trigger_visual(label: &str, cx: &UiCtx) -> El {
    let theme = cx.theme();
    row()
        .w_fit()
        .h(theme.control_height)
        .px(15.0)
        .center()
        .radius(theme.border_radius_base)
        .fill(theme.primary.base)
        .hover_fill(theme.primary.light_3)
        .child(
            text(label.to_owned())
                .font(theme.font_base())
                .color(Color::WHITE),
        )
}

fn render_preview_dialog(cx: &UiCtx) {
    let theme = cx.theme();
    let state = cx
        .store()
        .get::<PreviewModalState>(cx.scope(), PREVIEW_KEY)
        .unwrap_or_default();
    let store_close = cx.store().clone();
    let scope_close = cx.scope().to_owned();
    let _ = Dialog::new("upload-preview-dialog")
        .open(state.open)
        .title(if state.title.is_empty() {
            "Preview"
        } else {
            &state.title
        })
        .width_px(420.0)
        .body(
            col()
                .w_full()
                .center()
                .gap(12.0)
                .padding(16.0)
                .child(
                    el()
                        .w(280.0)
                        .h(180.0)
                        .center()
                        .radius(6.0)
                        .fill(theme.fill_color_lighter)
                        .border(1.0, theme.border_color_lighter)
                        .child(
                            ElIcon::new(&icons::PICTURE)
                                .size(48.0)
                                .color(theme.text_color_placeholder)
                                .build(cx),
                        ),
                )
                .child(
                    text(state.subtitle)
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                ),
        )
        .on_close_any(move |_tx: &mut Tx| {
            store_close.set(&scope_close, PREVIEW_KEY, PreviewModalState::default());
        })
        .build(cx);
}

fn build_basic(msg_ctrl: &MessageController, cx: &UiCtx) -> El {
    let msg_exceed = msg_ctrl.clone();
    let msg_prev = msg_ctrl.clone();
    Upload::new()
        .key("up-basic")
        .multiple(true)
        .limit(3)
        .accept(".jpg,.jpeg,.png,.svg")
        .default_file_list(vec![
            UploadFile::new("element-plus-logo.svg").uid(101),
            UploadFile::new("element-plus-logo2.svg").uid(102),
        ])
        .tip("jpg/png files with a size less than 500KB.")
        .on_exceed_handler(Rc::new(move |_, incoming, existing, _| {
            msg_exceed.push(MessageItem::warning(format!(
                "The limit is 3, you selected {} files this time, add up to {} totally",
                incoming.len(),
                incoming.len() + existing.len()
            )));
        }))
        .on_preview_handler(Rc::new(move |_, file, _| {
            msg_prev.push(MessageItem::info(format!("Preview: {}", file.name)));
        }))
        .build(cx)
}

fn build_limit_cover(msg_ctrl: &MessageController, cx: &UiCtx) -> El {
    let ctrl = UploadController::for_ctx(cx, "up-limit-cover");
    let ctrl_exceed = ctrl.clone();
    let host_exceed = Rc::clone(cx.host());
    let ctrl_submit = ctrl.clone();
    let msg_submit = msg_ctrl.clone();
    let theme = cx.theme();

    Upload::new()
        .key("up-limit-cover")
        .limit(1)
        .auto_upload(false)
        .default_file_list(vec![UploadFile::new("initial-report.pdf").uid(201).status(UploadStatus::Ready).percentage(0.0)])
        .trigger(primary_trigger_visual("select file", cx))
        .extra(
            Button::new("upload to server")
                .key("up-limit-cover-submit")
                .button_type(ButtonType::Success)
                .on_press_handler(TxHandler::from_erased(move |_, _| {
                    let count = ctrl_submit.submit();
                    msg_submit.push(MessageItem::success(format!(
                        "Uploaded {count} queued file(s)."
                    )));
                }))
                .build(cx),
        )
        .tip(
            text("limit 1 file, new file will cover the old file")
                .font(theme.font_extra_small())
                .color(theme.danger.base),
        )
        .on_exceed_handler(Rc::new(move |_, incoming, _, _| {
            if let Some(first) = incoming.first() {
                ctrl_exceed.clear_files();
                ctrl_exceed.add_paths(std::slice::from_ref(first), false, &host_exceed);
            }
        }))
        .build(cx)
}

fn build_avatar(msg_ctrl: &MessageController, cx: &UiCtx) -> El {
    let ctrl = UploadController::for_ctx(cx, "up-avatar");
    let latest = ctrl.files().pop();
    let theme = cx.theme();
    let msg_err = msg_ctrl.clone();

    let avatar_box = el()
        .w(178.0)
        .h(178.0)
        .center()
        .radius(6.0)
        .fill(theme.fill_color_blank)
        .border(1.0, theme.border_color)
        .border_dash(4.0, 3.0)
        .hover_border(theme.primary.base)
        .child(match latest {
            Some(file) => col()
                .center()
                .gap(8.0)
                .padding(12.0)
                .child(
                    ElIcon::new(&icons::PICTURE_FILLED)
                        .size(44.0)
                        .color(theme.primary.base)
                        .build(cx),
                )
                .child(
                    text(file.name)
                        .w(150.0)
                        .truncate()
                        .font(theme.font_extra_small())
                        .color(theme.text_color_regular),
                ),
            None => ElIcon::new(&icons::PLUS)
                .size(28.0)
                .color(theme.text_color_placeholder)
                .build(cx),
        });

    Upload::new()
        .key("up-avatar")
        .show_file_list(false)
        .accept(".jpg,.jpeg,image/jpeg")
        .trigger(avatar_box)
        .before_upload(move |file| {
            let lower = file.name.to_ascii_lowercase();
            if !(lower.ends_with(".jpg") || lower.ends_with(".jpeg")) {
                msg_err.push(MessageItem::error("Avatar picture must be JPG format!"));
                return false;
            }
            if file.size.is_some_and(|sz| sz > 2 * 1024 * 1024) {
                msg_err.push(MessageItem::error("Avatar picture size can not exceed 2MB!"));
                return false;
            }
            true
        })
        .build(cx)
}

fn build_photo_wall(cx: &UiCtx) -> El {
    let store_prev = cx.store().clone();
    let scope_prev = cx.scope().to_owned();
    Upload::new()
        .key("up-photo-wall")
        .list_type(UploadListType::PictureCard)
        .accept("image/*")
        .default_file_list(vec![
            UploadFile::new("food.jpeg").uid(301),
            UploadFile::new("plant-1.png").uid(302),
            UploadFile::new("food.jpeg").uid(303),
            UploadFile::new("plant-2.png").uid(304),
            UploadFile::new("food.jpeg").uid(305),
            UploadFile::new("figure-1.png").uid(306),
            UploadFile::new("food.jpeg").uid(307),
            UploadFile::new("figure-2.png").uid(308),
        ])
        .on_preview_handler(Rc::new(move |_, file, _| {
            open_preview(
                &store_prev,
                &scope_prev,
                file.name.clone(),
                format!("Status: {}", file.status.as_str()),
            );
        }))
        .build(cx)
}

fn build_custom_thumbnail(msg_ctrl: &MessageController, cx: &UiCtx) -> El {
    let ctrl = UploadController::for_ctx(cx, "up-custom-thumb");
    let store_prev = cx.store().clone();
    let scope_prev = cx.scope().to_owned();
    let msg_dl = msg_ctrl.clone();
    let ctrl_rm = ctrl.clone();

    Upload::new()
        .key("up-custom-thumb")
        .list_type(UploadListType::PictureCard)
        .auto_upload(false)
        .default_file_list(vec![
            UploadFile::new("cover.png").uid(401).status(UploadStatus::Ready),
            UploadFile::new("banner.jpg").uid(402).status(UploadStatus::Success),
        ])
        .file_renderer(move |file, _idx, inner_cx| {
            let theme = inner_cx.theme();
            let loc = inner_cx.locale();
            let f_prev = file.clone();
            let store_p = store_prev.clone();
            let scope_p = scope_prev.clone();
            let f_dl = file.clone();
            let msg_d = msg_dl.clone();
            let ctrl_d = ctrl_rm.clone();
            let uid = file.uid;

            el()
                .w(148.0)
                .h(148.0)
                .center()
                .hover_group_pointer()
                .fill(theme.fill_color_lighter)
                .child(
                    col()
                        .center()
                        .gap(6.0)
                        .child(
                            ElIcon::new(&icons::PICTURE)
                                .size(32.0)
                                .color(theme.text_color_placeholder)
                                .build(inner_cx),
                        )
                        .child(
                            text(file.name.clone())
                                .w(128.0)
                                .truncate()
                                .font(theme.font_extra_small())
                                .color(theme.text_color_secondary),
                        ),
                )
                .child(
                    row()
                        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        .center()
                        .gap(12.0)
                        .fill(theme.overlay_color_lighter)
                        .group_opacity(0.0, 1.0)
                        .child(
                            el()
                                .key(format!("up-ct-prev-{uid}"))
                                .w(24.0)
                                .h(24.0)
                                .center()
                                .role("button")
                                .label(loc.upload.preview.clone())
                                .focusable(true)
                                .keyboard_focus_only()
                                .cursor(Cursor::Pointer)
                                .on_press(TxHandler::from_erased(move |_, _| {
                                    open_preview(
                                        &store_p,
                                        &scope_p,
                                        f_prev.name.clone(),
                                        "Custom thumbnail slot preview".to_owned(),
                                    );
                                }))
                                .child(
                                    ElIcon::new(&icons::ZOOM_IN)
                                        .size(18.0)
                                        .color(Color::WHITE)
                                        .build(inner_cx),
                                ),
                        )
                        .child(
                            el()
                                .key(format!("up-ct-dl-{uid}"))
                                .w(24.0)
                                .h(24.0)
                                .center()
                                .role("button")
                                .label("Download")
                                .focusable(true)
                                .keyboard_focus_only()
                                .cursor(Cursor::Pointer)
                                .on_press(TxHandler::from_erased(move |_, _| {
                                    msg_d.push(MessageItem::info(format!(
                                        "Download requested: {}",
                                        f_dl.name
                                    )));
                                }))
                                .child(
                                    ElIcon::new(&icons::DOWNLOAD)
                                        .size(18.0)
                                        .color(Color::WHITE)
                                        .build(inner_cx),
                                ),
                        )
                        .child(
                            el()
                                .key(format!("up-ct-del-{uid}"))
                                .w(24.0)
                                .h(24.0)
                                .center()
                                .role("button")
                                .label(loc.upload.delete.clone())
                                .focusable(true)
                                .keyboard_focus_only()
                                .cursor(Cursor::Pointer)
                                .on_press(TxHandler::from_erased(move |_, _| {
                                    let _ = ctrl_d.remove(uid);
                                }))
                                .child(
                                    ElIcon::new(&icons::DELETE)
                                        .size(18.0)
                                        .color(Color::WHITE)
                                        .build(inner_cx),
                                ),
                        ),
                )
        })
        .build(cx)
}

fn build_file_list_with_thumbnail(cx: &UiCtx) -> El {
    Upload::new()
        .key("up-pic-list")
        .list_type(UploadListType::Picture)
        .trigger(primary_trigger_visual("Click to upload", cx))
        .default_file_list(vec![
            UploadFile::new("food.jpeg").uid(501),
            UploadFile::new("food2.jpeg").uid(502),
        ])
        .tip("jpg/png files with a size less than 500kb")
        .build(cx)
}

fn build_file_list_control(cx: &UiCtx) -> El {
    let ctrl = UploadController::for_ctx(cx, "up-file-list-ctrl");
    Upload::new()
        .key("up-file-list-ctrl")
        .multiple(true)
        .default_file_list(vec![
            UploadFile::new("food.jpeg").uid(601),
            UploadFile::new("food2.jpeg").uid(602),
        ])
        .tip("jpg/png files with a size less than 500kb")
        .on_change_handler(Rc::new(move |_, _, list, _| {
            if list.len() > 3 {
                ctrl.set_files(list[list.len() - 3..].to_vec());
            }
        }))
        .build(cx)
}

fn build_drag_and_drop(cx: &UiCtx) -> El {
    Upload::new()
        .key("up-drag")
        .drag(true)
        .multiple(true)
        .accept(".jpg,.jpeg,.png")
        .tip("jpg/png files with a size less than 500kb")
        .build(cx)
}

fn build_manual(msg_ctrl: &MessageController, cx: &UiCtx) -> El {
    let ctrl = UploadController::for_ctx(cx, "up-manual");
    let msg_submit = msg_ctrl.clone();

    Upload::new()
        .key("up-manual")
        .auto_upload(false)
        .default_file_list(vec![
            UploadFile::new("release-notes.md")
                .uid(701)
                .status(UploadStatus::Ready)
                .percentage(0.0),
        ])
        .trigger(primary_trigger_visual("select file", cx))
        .extra(
            Button::new("upload to server")
                .key("up-manual-submit")
                .button_type(ButtonType::Success)
                .on_press_handler(TxHandler::from_erased(move |_, _| {
                    let submitted = ctrl.submit();
                    msg_submit.push(MessageItem::success(format!(
                        "Submitted {submitted} file(s)."
                    )));
                }))
                .build(cx),
        )
        .tip("jpg/png files with a size less than 500kb")
        .build(cx)
}

fn build_directory(cx: &UiCtx) -> El {
    Upload::new()
        .key("up-directory")
        .drag(true)
        .directory(true)
        .multiple(true)
        .build(cx)
}

const UPLOAD_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "action", desc: "Target upload URL metadata", ty: "String", default: "\"#\"" },
    ApiRow { name: "multiple", desc: "Allow selecting multiple files", ty: "bool", default: "false" },
    ApiRow { name: "drag", desc: "Enable drag-and-drop dropzone via host", ty: "bool", default: "false" },
    ApiRow { name: "directory", desc: "Pick directory via `cx.host().pick_folder`", ty: "bool", default: "false" },
    ApiRow { name: "show_file_list", desc: "Show uploaded file list", ty: "bool", default: "true" },
    ApiRow { name: "accept", desc: "Accepted extensions or MIME types", ty: "String", default: "\"\"" },
    ApiRow { name: "file_list", desc: "Controlled file list (overrides store)", ty: "Option<Vec<UploadFile>>", default: "None" },
    ApiRow { name: "default_file_list", desc: "Initial uncontrolled file list seed", ty: "Vec<UploadFile>", default: "[]" },
    ApiRow { name: "auto_upload", desc: "Mark picked files Success immediately", ty: "bool", default: "true" },
    ApiRow { name: "list_type", desc: "Text, Picture, or PictureCard", ty: "UploadListType", default: "Text" },
    ApiRow { name: "disabled", desc: "Disable interaction (inherits FieldScope)", ty: "Option<bool>", default: "None" },
    ApiRow { name: "limit", desc: "Maximum number of files allowed", ty: "Option<usize>", default: "None" },
    ApiRow { name: "picture_card_size", desc: "Square thumbnail size for PictureCard", ty: "f32", default: "148.0" },
    ApiRow { name: "trigger", desc: "Custom trigger element slot", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "extra", desc: "Inline slot beside trigger (e.g. Submit)", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "tip", desc: "Helper text slot below trigger", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "file_renderer", desc: "Custom `#file` item slot renderer", ty: "Fn(&UploadFile, usize, &UiCtx)", default: "None" },
    ApiRow { name: "on_change", desc: "Invoked after adding a file", ty: "UploadFileListHook", default: "None" },
    ApiRow { name: "on_remove", desc: "Invoked after removing a file", ty: "UploadFileListHook", default: "None" },
    ApiRow { name: "on_preview", desc: "Invoked when clicking preview/name", ty: "UploadPreviewHook", default: "None" },
    ApiRow { name: "on_exceed", desc: "Invoked when count exceeds `limit`", ty: "UploadExceedHook", default: "None" },
    ApiRow { name: "before_upload", desc: "Return false to skip ingesting file", ty: "Fn(&UploadFile) -> bool", default: "None" },
    ApiRow { name: "before_remove", desc: "Return false to cancel removal", ty: "Fn(&UploadFile, &[UploadFile]) -> bool", default: "None" },
];
