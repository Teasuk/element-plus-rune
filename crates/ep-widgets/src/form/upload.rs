//! Element Plus `2.14.10` `Upload` (`Form`).
//!
//! Mirrors `.ref/element-plus/packages/components/upload/` and
//! `.ref/element-plus/packages/theme-chalk/src/upload.scss`:
//! - Strict pure-Rust host boundary: file/folder picking and OS drag-and-drop route exclusively
//!   through `cx.host()` (`pick_files` / `request_files`, `request_folder`, `attach_file_drop`,
//!   `load_image_file`, `file_metadata`, `list_folder_entries`) — zero blocking OS dialog crates.
//! - Instance-isolated uncontrolled state in `cx.store()` (zero `thread_local!`, zero global maps),
//!   while controlled `.file_list(...)` strictly overrides internal state.
//! - Supports `UploadListType::{Text, Picture, PictureCard}`, `drag` dropzone, `multiple`, `limit`,
//!   `accept`, `directory`, `auto_upload`, `show_file_list`, `disabled` (inheriting `FieldScope`),
//!   lazy `cx.locale().upload` copy, `.keyboard_focus_only()`, `Delete`/`Backspace` removal on
//!   focused items, and `0 FPS` idle.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use rune::{
    Color, Cursor, El, Key, KeyEvent, KeyHandler, Pixels, Shape, StateAccess, SurfaceFit, Tx,
    TxHandler, col, el, row, text,
};

use ep_primitives::circular_arc::{ArcCap, CircularArcSpec, build_circular_arc_ctx};
use ep_primitives::context::UiCtx;
use ep_primitives::core_icons::{
    CHECK, CIRCLE_CHECK, CIRCLE_CLOSE, DELETE, DOCUMENT, PICTURE, PLUS, UPLOAD_FILLED, ZOOM_IN,
};
use ep_primitives::host::{
    DesktopHost, FileDialogOptions, FileDropHooks, FileFilter, HostState,
};
use ep_primitives::icons::ElIcon;
use ep_primitives::primitives::{CloseIconButton, PartModifiers, Slot};
use ep_primitives::store::WidgetStore;
use ep_tokens::theme::ElTheme;

use crate::basic::Button;

const UPLOAD_RADIUS: f32 = 6.0;
const DRAGGER_PADDING_Y: f32 = 40.0;
const DRAGGER_PADDING_X: f32 = 10.0;
const DRAGGER_ICON_SIZE: f32 = 67.0;
const DEFAULT_PICTURE_CARD_SIZE: f32 = 148.0;
const PICTURE_CARD_GAP: f32 = 8.0;
const PICTURE_THUMB_SIZE: f32 = 70.0;
const LIST_ITEM_RADIUS: f32 = 4.0;
const CORNER_BADGE_SIZE: f32 = 30.0;
const CORNER_CHECK_SIZE: f32 = 12.0;

static NEXT_FILE_UID: AtomicU64 = AtomicU64::new(1);

/// Generates a monotonically increasing unique file identifier matching Element Plus `genFileId`.
pub fn gen_file_id() -> u64 {
    NEXT_FILE_UID.fetch_add(1, Ordering::Relaxed)
}

/// Upload lifecycle status matching Element Plus `UploadStatus`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum UploadStatus {
    /// Queued locally (used when `auto_upload` is `false`).
    #[default]
    Ready,
    /// Transfer in progress (`percentage` in `0.0..=100.0`).
    Uploading,
    /// Completed successfully.
    Success,
    /// Failed or rejected.
    Fail,
}

impl UploadStatus {
    /// Canonical Element Plus status string (`"ready"`, `"uploading"`, `"success"`, `"fail"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::Uploading => "uploading",
            Self::Success => "success",
            Self::Fail => "fail",
        }
    }
}

/// File list presentation mode matching Element Plus `UploadProps['listType']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum UploadListType {
    /// Compact single-line file rows (`list-type="text"`).
    #[default]
    Text,
    /// Bordered horizontal cards with `70×70` thumbnails (`list-type="picture"`).
    Picture,
    /// Square photo-wall cards (`148×148` default) with hover action overlay (`list-type="picture-card"`).
    PictureCard,
}

impl UploadListType {
    /// Canonical Element Plus list-type string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Picture => "picture",
            Self::PictureCard => "picture-card",
        }
    }
}

/// Semantic sub-parts of [`Upload`] customizable via [`PartModifiers<UploadPart>`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UploadPart {
    Root,
    Trigger,
    Dragger,
    Tip,
    List,
    Item,
}

/// File metadata record matching Element Plus `UploadFile` / `UploadUserFile`.
#[derive(Clone, Debug, PartialEq)]
pub struct UploadFile {
    pub uid: u64,
    pub name: String,
    pub percentage: f32,
    pub status: UploadStatus,
    pub size: Option<u64>,
    pub url: Option<String>,
    pub path: Option<PathBuf>,
    pub mime_type: Option<String>,
    pub is_directory: bool,
}

impl UploadFile {
    /// Creates an uploaded (`Success`, `100%`) file record with a generated `uid`.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            uid: gen_file_id(),
            name: name.into(),
            percentage: 100.0,
            status: UploadStatus::Success,
            size: None,
            url: None,
            path: None,
            mime_type: None,
            is_directory: false,
        }
    }

    /// Creates a file record from a host-selected [`Path`].
    pub fn from_path(path: impl Into<PathBuf>, uid: u64, auto_upload: bool) -> Self {
        let p = path.into();
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| p.to_string_lossy().into_owned());
        let url = Some(p.to_string_lossy().into_owned());
        let (status, percentage) = if auto_upload {
            (UploadStatus::Success, 100.0)
        } else {
            (UploadStatus::Ready, 0.0)
        };
        Self {
            uid,
            name,
            percentage,
            status,
            size: None,
            url,
            path: Some(p),
            mime_type: None,
            is_directory: false,
        }
    }

    /// Overrides the unique identifier.
    pub fn uid(mut self, uid: u64) -> Self {
        self.uid = uid;
        self
    }

    /// Sets the upload progress percentage (`0.0..=100.0`).
    pub fn percentage(mut self, pct: f32) -> Self {
        self.percentage = if pct.is_finite() {
            pct.clamp(0.0, 100.0)
        } else {
            0.0
        };
        self
    }

    /// Sets the lifecycle [`UploadStatus`].
    pub fn status(mut self, status: UploadStatus) -> Self {
        self.status = status;
        self
    }

    /// Sets the file size in bytes.
    pub fn size(mut self, bytes: u64) -> Self {
        self.size = Some(bytes);
        self
    }

    /// Sets the preview or remote URL string.
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    /// Sets the local filesystem path (used for host thumbnail decoding).
    pub fn path(mut self, path: impl Into<PathBuf>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// Sets the MIME type string.
    pub fn mime_type(mut self, mime: impl Into<String>) -> Self {
        self.mime_type = Some(mime.into());
        self
    }

    /// Marks this record as a directory entry.
    pub fn is_directory(mut self, is_dir: bool) -> Self {
        self.is_directory = is_dir;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
struct UploadFilesState(Vec<UploadFile>);

#[derive(Clone, Debug, PartialEq, Eq)]
struct UploadMetaState {
    next_uid: u64,
    drag_over: bool,
    focused_uid: Option<u64>,
}

impl Default for UploadMetaState {
    fn default() -> Self {
        Self {
            next_uid: 1,
            drag_over: false,
            focused_uid: None,
        }
    }
}

#[derive(Default)]
struct UploadThumbCache(Vec<(u64, Pixels)>);

impl UploadThumbCache {
    fn get(&self, uid: u64) -> Option<&Pixels> {
        self.0.iter().find_map(|(id, px)| (*id == uid).then_some(px))
    }

    fn insert(&mut self, uid: u64, px: Pixels) {
        if let Some(slot) = self.0.iter_mut().find(|(id, _)| *id == uid) {
            slot.1 = px;
        } else {
            self.0.push((uid, px));
        }
    }

    fn remove(&mut self, uid: u64) {
        self.0.retain(|(id, _)| *id != uid);
    }

    fn retain_uids(&mut self, keep: &[UploadFile]) {
        self.0.retain(|(id, _)| keep.iter().any(|f| f.uid == *id));
    }
}

fn files_store_key(base_key: &str) -> String {
    format!("{base_key}::files")
}

fn meta_store_key(base_key: &str) -> String {
    format!("{base_key}::meta")
}

fn thumbs_store_key(base_key: &str) -> String {
    format!("{base_key}::thumbs")
}

/// Imperative handle to an [`Upload`] instance's `WidgetStore` state, mirroring Element Plus
/// `UploadInstance` (`submit`, `clearFiles`, `abort`, `handleStart`, `handleRemove`).
#[derive(Clone)]
pub struct UploadController {
    store: WidgetStore,
    scope: String,
    base_key: String,
}

impl UploadController {
    /// Creates a controller targeting `(scope, base_key)` inside `store`.
    pub fn new(
        store: WidgetStore,
        scope: impl Into<String>,
        base_key: impl Into<String>,
    ) -> Self {
        Self {
            store,
            scope: scope.into(),
            base_key: base_key.into(),
        }
    }

    /// Creates a controller bound to the active `cx.store()` and `cx.scope()`.
    pub fn for_ctx(cx: &UiCtx, base_key: impl Into<String>) -> Self {
        Self::new(cx.store().clone(), cx.scope(), base_key)
    }

    /// Returns a snapshot of the current file list.
    pub fn files(&self) -> Vec<UploadFile> {
        self.store
            .get::<UploadFilesState>(&self.scope, &files_store_key(&self.base_key))
            .map_or_else(Vec::new, |s| s.0)
    }

    /// Replaces the stored file list and prunes stale cached thumbnails.
    pub fn set_files(&self, files: Vec<UploadFile>) {
        self.store.update_in_place_silent(
            &self.scope,
            &thumbs_store_key(&self.base_key),
            UploadThumbCache::default,
            |cache| cache.retain_uids(&files),
        );
        self.store.set(
            &self.scope,
            &files_store_key(&self.base_key),
            UploadFilesState(files),
        );
    }

    /// Allocates a store-isolated unique file ID.
    pub fn alloc_uid(&self) -> u64 {
        let mut allocated = 1;
        self.store.update_in_place_silent(
            &self.scope,
            &meta_store_key(&self.base_key),
            UploadMetaState::default,
            |meta| {
                allocated = meta.next_uid;
                meta.next_uid = meta.next_uid.saturating_add(1);
            },
        );
        allocated
    }

    /// Builds [`UploadFile`] entries from `paths` (reading host metadata when available)
    /// and appends them to the stored file list.
    pub fn add_paths(
        &self,
        paths: &[PathBuf],
        auto_upload: bool,
        host: &Rc<dyn DesktopHost>,
    ) -> Vec<UploadFile> {
        let mut added = Vec::with_capacity(paths.len());
        let mut files = self.files();
        for p in paths {
            let uid = self.alloc_uid();
            let mut file = UploadFile::from_path(p.clone(), uid, auto_upload);
            if let Some((sz, mime)) = host.file_metadata(p) {
                file.size = Some(sz);
                file.mime_type = mime;
            }
            if let Some(px) = host.load_image_file(p) {
                self.store.update_in_place_silent(
                    &self.scope,
                    &thumbs_store_key(&self.base_key),
                    UploadThumbCache::default,
                    |cache| cache.insert(uid, px),
                );
            }
            added.push(file.clone());
            files.push(file);
        }
        self.set_files(files);
        added
    }

    /// Appends a pre-constructed [`UploadFile`] to the stored file list.
    pub fn add_file(&self, file: UploadFile) {
        let mut files = self.files();
        files.push(file);
        self.set_files(files);
    }

    /// Transitions all [`UploadStatus::Ready`] files to [`UploadStatus::Success`] (`100%`).
    /// Returns the number of files submitted.
    pub fn submit(&self) -> usize {
        let mut files = self.files();
        let mut count = 0;
        for f in &mut files {
            if f.status == UploadStatus::Ready {
                f.status = UploadStatus::Success;
                f.percentage = 100.0;
                count += 1;
            }
        }
        if count > 0 {
            self.set_files(files);
        }
        count
    }

    /// Removes a single file by `uid`. Returns the removed record if present.
    pub fn remove(&self, uid: u64) -> Option<UploadFile> {
        let mut files = self.files();
        let pos = files.iter().position(|f| f.uid == uid)?;
        let removed = files.remove(pos);
        self.store.update_in_place_silent(
            &self.scope,
            &thumbs_store_key(&self.base_key),
            UploadThumbCache::default,
            |cache| cache.remove(uid),
        );
        self.store.update_in_place_silent(
            &self.scope,
            &meta_store_key(&self.base_key),
            UploadMetaState::default,
            |meta| {
                if meta.focused_uid == Some(uid) {
                    meta.focused_uid = None;
                }
            },
        );
        self.set_files(files);
        Some(removed)
    }

    /// Removes all files from the stored list.
    pub fn clear_files(&self) {
        self.set_files(Vec::new());
    }

    /// Removes files matching any status in `statuses`.
    pub fn clear_files_by_status(&self, statuses: &[UploadStatus]) {
        let files = self
            .files()
            .into_iter()
            .filter(|f| !statuses.contains(&f.status))
            .collect();
        self.set_files(files);
    }

    /// Returns whether an OS file drag is currently hovering the dropzone.
    pub fn is_drag_over(&self) -> bool {
        self.store
            .read_with(&self.scope, &meta_store_key(&self.base_key), |m: &UploadMetaState| {
                m.drag_over
            })
            .unwrap_or(false)
    }

    /// Updates the dropzone drag-over flag. Returns `true` when the flag changed.
    pub fn set_drag_over(&self, over: bool) -> bool {
        let mut changed = false;
        self.store.update_in_place(
            &self.scope,
            &meta_store_key(&self.base_key),
            UploadMetaState::default,
            |meta| {
                if meta.drag_over != over {
                    meta.drag_over = over;
                    changed = true;
                }
            },
        );
        changed
    }

    /// Returns the currently focused item UID, if tracked.
    pub fn focused_uid(&self) -> Option<u64> {
        self.store
            .read_with(&self.scope, &meta_store_key(&self.base_key), |m: &UploadMetaState| {
                m.focused_uid
            })
            .flatten()
    }
}

/// Parses an Element Plus `accept` string (e.g. `".jpg,.png,image/jpeg,application/pdf"`)
/// into deduplicated lowercase file extensions without leading dots.
pub fn parse_accept_extensions(accept: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut push_unique = |ext: &str| {
        if !ext.is_empty() && !out.iter().any(|existing: &String| existing == ext) {
            out.push(ext.to_owned());
        }
    };
    for raw in accept.split(',') {
        let token = raw.trim().to_ascii_lowercase();
        if token.is_empty() || token == "*/*" || token == "*" {
            continue;
        }
        if let Some(ext) = token.strip_prefix('.') {
            push_unique(ext);
            continue;
        }
        match token.as_str() {
            "image/*" => {
                for e in ["png", "jpg", "jpeg", "gif", "webp", "bmp", "svg"] {
                    push_unique(e);
                }
            }
            "image/jpeg" | "image/jpg" => {
                push_unique("jpg");
                push_unique("jpeg");
            }
            "image/png" => push_unique("png"),
            "image/gif" => push_unique("gif"),
            "image/webp" => push_unique("webp"),
            "image/bmp" => push_unique("bmp"),
            "image/svg+xml" => push_unique("svg"),
            "application/pdf" => push_unique("pdf"),
            "text/plain" => push_unique("txt"),
            "text/csv" => push_unique("csv"),
            "application/json" => push_unique("json"),
            other => {
                if !other.contains('/') {
                    push_unique(other);
                }
            }
        }
    }
    out
}

fn build_dialog_options(
    title: Option<&str>,
    multiple: bool,
    accept: &str,
) -> FileDialogOptions {
    let mut opts = FileDialogOptions::new().multiple(multiple);
    if let Some(t) = title {
        opts = opts.title(t);
    }
    let exts = parse_accept_extensions(accept);
    if !exts.is_empty() {
        opts = opts.filter(FileFilter::new(accept.trim(), exts));
    }
    opts
}

/// Callback invoked when a file is selected, updated, or removed.
pub type UploadFileListHook =
    Rc<dyn Fn(StateAccess<'_>, &UploadFile, &[UploadFile], &mut Tx)>;
/// Callback invoked when a file row or preview action is clicked.
pub type UploadPreviewHook = Rc<dyn Fn(StateAccess<'_>, &UploadFile, &mut Tx)>;
/// Callback invoked when incoming files exceed `limit`.
pub type UploadExceedHook = Rc<dyn Fn(StateAccess<'_>, &[PathBuf], &[UploadFile], &mut Tx)>;
/// Guard called before ingesting a file; returning `false` skips it.
pub type UploadBeforeUploadHook = Rc<dyn Fn(&UploadFile) -> bool>;
/// Guard called before removing a file; returning `false` cancels removal.
pub type UploadBeforeRemoveHook = Rc<dyn Fn(&UploadFile, &[UploadFile]) -> bool>;
/// Custom `#file` slot renderer receiving `(file, index, cx)`.
pub type UploadFileRenderer = Rc<dyn Fn(&UploadFile, usize, &UiCtx) -> El>;

#[derive(Clone, Default)]
struct UploadCallbacks {
    on_change: Option<UploadFileListHook>,
    on_remove: Option<UploadFileListHook>,
    on_preview: Option<UploadPreviewHook>,
    on_exceed: Option<UploadExceedHook>,
    on_success: Option<UploadFileListHook>,
    on_error: Option<UploadFileListHook>,
    before_upload: Option<UploadBeforeUploadHook>,
    before_remove: Option<UploadBeforeRemoveHook>,
}

struct IngestParams {
    ctrl: UploadController,
    host: Rc<dyn DesktopHost>,
    multiple: bool,
    limit: Option<usize>,
    auto_upload: bool,
    is_directory: bool,
    load_thumbs: bool,
    controlled: bool,
    callbacks: UploadCallbacks,
}

fn ingest_paths(params: &IngestParams, mut sa: StateAccess<'_>, mut paths: Vec<PathBuf>, tx: &mut Tx) {
    if paths.is_empty() {
        tx.live_only();
        return;
    }
    if !params.multiple && paths.len() > 1 {
        paths.truncate(1);
    }

    let mut files = params.ctrl.files();
    if let Some(max) = params.limit
        && files.len().saturating_add(paths.len()) > max
    {
        if let Some(on_exceed) = &params.callbacks.on_exceed {
            on_exceed(sa.reborrow(), &paths, &files, tx);
        } else {
            tx.live_only();
        }
        return;
    }

    let mut added_any = false;
    for path in paths {
        let uid = params.ctrl.alloc_uid();
        let mut record = UploadFile::from_path(path.clone(), uid, params.auto_upload);
        record.is_directory = params.is_directory;
        if let Some((sz, mime)) = params.host.file_metadata(&path) {
            record.size = Some(sz);
            record.mime_type = mime;
        }
        if let Some(before) = &params.callbacks.before_upload
            && !before(&record)
        {
            if let Some(on_error) = &params.callbacks.on_error {
                let mut failed = record.clone();
                failed.status = UploadStatus::Fail;
                on_error(sa.reborrow(), &failed, &files, tx);
            }
            continue;
        }
        if params.load_thumbs
            && let Some(px) = params.host.load_image_file(&path)
        {
            params.ctrl.store.update_in_place_silent(
                &params.ctrl.scope,
                &thumbs_store_key(&params.ctrl.base_key),
                UploadThumbCache::default,
                |cache| cache.insert(uid, px),
            );
        }
        added_any = true;
        files.push(record.clone());
        if !params.controlled {
            params.ctrl.set_files(files.clone());
        }
        if params.auto_upload
            && let Some(on_success) = &params.callbacks.on_success
        {
            on_success(sa.reborrow(), &record, &files, tx);
        }
        if let Some(on_change) = &params.callbacks.on_change {
            on_change(sa.reborrow(), &record, &files, tx);
        }
    }

    if !added_any {
        tx.live_only();
    }
}

fn remove_file_by_uid(
    ctrl: &UploadController,
    uid: u64,
    controlled: bool,
    callbacks: &UploadCallbacks,
    mut sa: StateAccess<'_>,
    tx: &mut Tx,
) {
    let files = ctrl.files();
    let Some(pos) = files.iter().position(|f| f.uid == uid) else {
        tx.live_only();
        return;
    };
    let target = files[pos].clone();
    if let Some(before_remove) = &callbacks.before_remove
        && !before_remove(&target, &files)
    {
        tx.live_only();
        return;
    }

    let mut next = files;
    next.remove(pos);
    if !controlled {
        ctrl.store.update_in_place_silent(
            &ctrl.scope,
            &thumbs_store_key(&ctrl.base_key),
            UploadThumbCache::default,
            |cache| cache.remove(uid),
        );
        ctrl.store.update_in_place_silent(
            &ctrl.scope,
            &meta_store_key(&ctrl.base_key),
            UploadMetaState::default,
            |meta| {
                if meta.focused_uid == Some(uid) {
                    meta.focused_uid = None;
                }
            },
        );
        ctrl.set_files(next.clone());
    }
    if let Some(on_remove) = &callbacks.on_remove {
        on_remove(sa.reborrow(), &target, &next, tx);
    }
}

/// Element Plus `2.14.10` `Upload` builder (`<el-upload>`).
pub struct Upload {
    key: Option<String>,
    action: String,
    multiple: bool,
    drag: bool,
    directory: bool,
    show_file_list: bool,
    accept: String,
    file_list: Option<Vec<UploadFile>>,
    default_file_list: Vec<UploadFile>,
    auto_upload: bool,
    list_type: UploadListType,
    disabled: Option<bool>,
    limit: Option<usize>,
    dialog_title: Option<String>,
    picture_card_size: f32,
    trigger: Option<Slot>,
    extra: Option<Slot>,
    tip: Option<Slot>,
    dragger_content: Option<Slot>,
    file_renderer: Option<UploadFileRenderer>,
    callbacks: UploadCallbacks,
    parts: PartModifiers<UploadPart>,
}

impl Default for Upload {
    fn default() -> Self {
        Self::new()
    }
}

impl Upload {
    /// Creates an [`Upload`] widget with Element Plus defaults (`list_type = Text`,
    /// `show_file_list = true`, `auto_upload = true`).
    pub fn new() -> Self {
        Self {
            key: None,
            action: "#".to_owned(),
            multiple: false,
            drag: false,
            directory: false,
            show_file_list: true,
            accept: String::new(),
            file_list: None,
            default_file_list: Vec::new(),
            auto_upload: true,
            list_type: UploadListType::Text,
            disabled: None,
            limit: None,
            dialog_title: None,
            picture_card_size: DEFAULT_PICTURE_CARD_SIZE,
            trigger: None,
            extra: None,
            tip: None,
            dragger_content: None,
            file_renderer: None,
            callbacks: UploadCallbacks::default(),
            parts: PartModifiers::new(),
        }
    }

    /// Sets the stable element key and `WidgetStore` namespace key.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the upload target URL metadata (preserved for API parity).
    pub fn action(mut self, action: impl Into<String>) -> Self {
        self.action = action.into();
        self
    }

    /// Allows picking multiple files at once.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    /// Renders a dashed drag-and-drop dropzone wired through `cx.host().attach_file_drop(...)`.
    pub fn drag(mut self, drag: bool) -> Self {
        self.drag = drag;
        self
    }

    /// Enables directory picking via `cx.host().request_folder(...)` / `pick_folder(...)`.
    pub fn directory(mut self, directory: bool) -> Self {
        self.directory = directory;
        self
    }

    /// Shows or hides the uploaded file list below the trigger (`true` by default).
    pub fn show_file_list(mut self, show: bool) -> Self {
        self.show_file_list = show;
        self
    }

    /// Sets accepted file types (comma-separated extensions or MIME types, e.g. `".jpg,.png"`).
    pub fn accept(mut self, accept: impl Into<String>) -> Self {
        self.accept = accept.into();
        self
    }

    /// Sets a controlled file list (caller truth always wins over `WidgetStore`).
    pub fn file_list(mut self, files: Vec<UploadFile>) -> Self {
        self.file_list = Some(files);
        self
    }

    /// Seeds the initial file list for uncontrolled mode (`cx.store()`).
    pub fn default_file_list(mut self, files: Vec<UploadFile>) -> Self {
        self.default_file_list = files;
        self
    }

    /// When `true` (default), picked files immediately transition to [`UploadStatus::Success`];
    /// when `false`, they stay [`UploadStatus::Ready`] until [`UploadController::submit`] runs.
    pub fn auto_upload(mut self, auto: bool) -> Self {
        self.auto_upload = auto;
        self
    }

    /// Sets the file list presentation ([`UploadListType`]).
    pub fn list_type(mut self, list_type: UploadListType) -> Self {
        self.list_type = list_type;
        self
    }

    /// Disables file picking, drag-and-drop, and removal (also inherits `FieldScope::disabled`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Sets the maximum allowed number of files.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Sets an optional title forwarded in [`FileDialogOptions`].
    pub fn dialog_title(mut self, title: impl Into<String>) -> Self {
        self.dialog_title = Some(title.into());
        self
    }

    /// Overrides the square card dimension used in [`UploadListType::PictureCard`] (default `148px`).
    pub fn picture_card_size(mut self, px: f32) -> Self {
        self.picture_card_size = if px.is_finite() { px.max(48.0) } else { DEFAULT_PICTURE_CARD_SIZE };
        self
    }

    /// Sets a custom trigger slot (wrapped in a pressable host-picker container).
    pub fn trigger(mut self, trigger: impl Into<Slot>) -> Self {
        self.trigger = Some(trigger.into());
        self
    }

    /// Sets an optional inline slot rendered beside the trigger (e.g. a manual Submit button).
    pub fn extra(mut self, extra: impl Into<Slot>) -> Self {
        self.extra = Some(extra.into());
        self
    }

    /// Sets the helper tip rendered below the trigger (`.el-upload__tip`).
    pub fn tip(mut self, tip: impl Into<Slot>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    /// Sets custom inner content for the drag dropzone.
    pub fn dragger_content(mut self, content: impl Into<Slot>) -> Self {
        self.dragger_content = Some(content.into());
        self
    }

    /// Overrides per-item rendering (`#file` slot).
    pub fn file_renderer(mut self, f: impl Fn(&UploadFile, usize, &UiCtx) -> El + 'static) -> Self {
        self.file_renderer = Some(Rc::new(f));
        self
    }

    /// Typed `on_change` callback invoked after a file is added.
    pub fn on_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &UploadFile, &[UploadFile]) + 'static,
    ) -> Self {
        self.callbacks.on_change = Some(Rc::new(move |sa, file, list, _| {
            if let Some(s) = sa.cast::<S>() {
                f(s, file, list);
            }
        }));
        self
    }

    /// State-erased `on_change` handler.
    pub fn on_change_handler(mut self, f: UploadFileListHook) -> Self {
        self.callbacks.on_change = Some(f);
        self
    }

    /// Typed `on_remove` callback invoked after a file is removed.
    pub fn on_remove<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &UploadFile, &[UploadFile]) + 'static,
    ) -> Self {
        self.callbacks.on_remove = Some(Rc::new(move |sa, file, list, _| {
            if let Some(s) = sa.cast::<S>() {
                f(s, file, list);
            }
        }));
        self
    }

    /// State-erased `on_remove` handler.
    pub fn on_remove_handler(mut self, f: UploadFileListHook) -> Self {
        self.callbacks.on_remove = Some(f);
        self
    }

    /// Typed `on_preview` callback invoked when a file name or preview button is clicked.
    pub fn on_preview<S: 'static>(mut self, f: impl Fn(&mut S, &UploadFile) + 'static) -> Self {
        self.callbacks.on_preview = Some(Rc::new(move |sa, file, _| {
            if let Some(s) = sa.cast::<S>() {
                f(s, file);
            }
        }));
        self
    }

    /// State-erased `on_preview` handler.
    pub fn on_preview_handler(mut self, f: UploadPreviewHook) -> Self {
        self.callbacks.on_preview = Some(f);
        self
    }

    /// Typed `on_exceed` callback invoked when adding files would exceed `limit`.
    pub fn on_exceed<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &[PathBuf], &[UploadFile]) + 'static,
    ) -> Self {
        self.callbacks.on_exceed = Some(Rc::new(move |sa, paths, list, _| {
            if let Some(s) = sa.cast::<S>() {
                f(s, paths, list);
            }
        }));
        self
    }

    /// State-erased `on_exceed` handler.
    pub fn on_exceed_handler(mut self, f: UploadExceedHook) -> Self {
        self.callbacks.on_exceed = Some(f);
        self
    }

    /// Typed `on_success` callback invoked when a file transitions to [`UploadStatus::Success`].
    pub fn on_success<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &UploadFile, &[UploadFile]) + 'static,
    ) -> Self {
        self.callbacks.on_success = Some(Rc::new(move |sa, file, list, _| {
            if let Some(s) = sa.cast::<S>() {
                f(s, file, list);
            }
        }));
        self
    }

    /// State-erased `on_success` handler.
    pub fn on_success_handler(mut self, f: UploadFileListHook) -> Self {
        self.callbacks.on_success = Some(f);
        self
    }

    /// Typed `on_error` callback invoked when `before_upload` rejects a file.
    pub fn on_error<S: 'static>(
        mut self,
        f: impl Fn(&mut S, &UploadFile, &[UploadFile]) + 'static,
    ) -> Self {
        self.callbacks.on_error = Some(Rc::new(move |sa, file, list, _| {
            if let Some(s) = sa.cast::<S>() {
                f(s, file, list);
            }
        }));
        self
    }

    /// State-erased `on_error` handler.
    pub fn on_error_handler(mut self, f: UploadFileListHook) -> Self {
        self.callbacks.on_error = Some(f);
        self
    }

    /// Guard called before each picked/dropped file is ingested; return `false` to skip it.
    pub fn before_upload(mut self, f: impl Fn(&UploadFile) -> bool + 'static) -> Self {
        self.callbacks.before_upload = Some(Rc::new(f));
        self
    }

    /// Guard called before removing a file; return `false` to keep it in the list.
    pub fn before_remove(
        mut self,
        f: impl Fn(&UploadFile, &[UploadFile]) -> bool + 'static,
    ) -> Self {
        self.callbacks.before_remove = Some(Rc::new(f));
        self
    }

    /// Applies bulk sub-part modifiers.
    pub fn parts(mut self, parts: PartModifiers<UploadPart>) -> Self {
        self.parts = parts;
        self
    }

    /// Registers a modifier for a single semantic [`UploadPart`].
    pub fn map_part(
        mut self,
        part: UploadPart,
        f: impl Fn(El, &ElTheme) -> El + 'static,
    ) -> Self {
        self.parts = self.parts.map_part(part, f);
        self
    }

    /// Builds the [`Upload`] element using the unified `&UiCtx` protocol.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let locale = cx.locale();
        let disabled = self.disabled.unwrap_or(false) || cx.field_disabled();
        let base_key = self.key.unwrap_or_else(|| "ep-upload".to_owned());
        let controlled = self.file_list.is_some();
        let ctrl = UploadController::for_ctx(cx, base_key.clone());

        // Resolve controlled/uncontrolled file list in `cx.store()`.
        let controlled_wrapped = self.file_list.map(UploadFilesState);
        let default_list = self.default_file_list;
        let files = cx
            .store()
            .resolve_state(
                cx.scope(),
                &files_store_key(&base_key),
                controlled_wrapped.as_ref(),
                || UploadFilesState(default_list),
            )
            .0;

        // Touch metadata and thumbnail cache epochs each frame so GC preserves live state.
        let drag_over = ctrl.is_drag_over();
        let focused_uid = ctrl.focused_uid();
        let load_thumbs = matches!(
            self.list_type,
            UploadListType::Picture | UploadListType::PictureCard
        );

        // Lazily populate thumbnails from `cx.host()` when supported (silent, no rev bump).
        if load_thumbs {
            for f in &files {
                if let Some(p) = &f.path {
                    let already_cached = cx
                        .store()
                        .read_with(cx.scope(), &thumbs_store_key(&base_key), |c: &UploadThumbCache| {
                            c.get(f.uid).is_some()
                        })
                        .unwrap_or(false);
                    if !already_cached
                        && let Some(px) = cx.host().load_image_file(p)
                    {
                        cx.store().update_in_place_silent(
                            cx.scope(),
                            &thumbs_store_key(&base_key),
                            UploadThumbCache::default,
                            |c| c.insert(f.uid, px),
                        );
                    }
                }
            }
        }

        let _ = self.action; // Kept for Element Plus API parity.

        let ingest = Rc::new(IngestParams {
            ctrl: ctrl.clone(),
            host: Rc::clone(cx.host()),
            multiple: self.multiple,
            limit: self.limit,
            auto_upload: self.auto_upload,
            is_directory: self.directory,
            load_thumbs,
            controlled,
            callbacks: self.callbacks.clone(),
        });

        let dialog_opts = build_dialog_options(
            self.dialog_title.as_deref(),
            self.multiple,
            &self.accept,
        );
        let accept_exts = parse_accept_extensions(&self.accept);
        let pick_handler = build_pick_handler(
            disabled,
            self.directory,
            dialog_opts,
            Rc::clone(&ingest),
        );

        let trigger_key = format!("{base_key}/trigger");
        let trigger_el = if self.drag {
            self.parts.apply_part(
                UploadPart::Dragger,
                build_dragger(
                    cx,
                    &base_key,
                    disabled,
                    drag_over,
                    self.directory,
                    self.dragger_content,
                    accept_exts,
                    pick_handler,
                    ctrl.clone(),
                    Rc::clone(&ingest),
                ),
                theme,
            )
        } else if self.list_type == UploadListType::PictureCard {
            self.parts.apply_part(
                UploadPart::Trigger,
                build_picture_card_trigger(
                    cx,
                    &trigger_key,
                    self.picture_card_size,
                    disabled,
                    self.trigger,
                    pick_handler,
                ),
                theme,
            )
        } else {
            let trig_node = match self.trigger {
                Some(slot) => el()
                    .key(trigger_key)
                    .w_fit()
                    .role("button")
                    .label(locale.upload.continue_text.clone())
                    .focusable(!disabled)
                    .keyboard_focus_only()
                    .press_on_return()
                    .cursor(if disabled {
                        Cursor::NotAllowed
                    } else {
                        Cursor::Pointer
                    })
                    .on_press(pick_handler)
                    .child(slot.render_el(cx)),
                None => Button::new(locale.upload.continue_text.as_str())
                .key(trigger_key)
                .primary()
                .disabled(disabled)
                .on_press_handler(pick_handler)
                .build(cx),
            };
            self.parts.apply_part(UploadPart::Trigger, trig_node, theme)
        };

        let tip_el = self.tip.map(|slot| {
            let node = el()
                .key(format!("{base_key}/tip"))
                .w_full()
                .min_w(0.0)
                .child(match slot {
                    Slot::Text(s) => text(s)
                        .w_full()
                        .min_w(0.0)
                        .font(theme.font_extra_small())
                        .color(theme.text_color_regular)
                        .wrap(),
                    other => other.render_el(cx),
                });
            self.parts.apply_part(UploadPart::Tip, node, theme)
        });

        let root = if self.list_type == UploadListType::PictureCard && !self.drag {
            let mut wall = row()
                .key(base_key.clone())
                .w_full()
                .min_w(0.0)
                .flex_wrap()
                .gap(PICTURE_CARD_GAP);
            if self.show_file_list {
                for (idx, file) in files.iter().enumerate() {
                    let item = build_picture_card_item(
                        cx,
                        &base_key,
                        file,
                        idx,
                        self.picture_card_size,
                        disabled,
                        &ctrl,
                        controlled,
                        &self.callbacks,
                        self.file_renderer.as_ref(),
                    );
                    wall = wall.child(self.parts.apply_part(UploadPart::Item, item, theme));
                }
            }
            wall = wall.child(trigger_el);
            let mut wrap = col().w_full().min_w(0.0).gap(7.0).child(wall);
            if let Some(t) = tip_el {
                wrap = wrap.child(t);
            }
            if let Some(extra) = self.extra {
                wrap = wrap.child(row().flex_wrap().gap(8.0).child(extra.render_el(cx)));
            }
            wrap
        } else {
            let top_row = if self.drag {
                let mut d = col().w_full().min_w(0.0).gap(8.0).child(trigger_el);
                if let Some(extra) = self.extra {
                    d = d.child(row().flex_wrap().gap(8.0).child(extra.render_el(cx)));
                }
                d
            } else {
                let mut r = row()
                    .w_full()
                    .flex_wrap()
                    .center_y()
                    .gap(12.0)
                    .child(trigger_el);
                if let Some(extra) = self.extra {
                    r = r.child(extra.render_el(cx));
                }
                col().w_full().min_w(0.0).child(r)
            };
            let mut wrap = col()
                .key(base_key.clone())
                .w_full()
                .min_w(0.0)
                .gap(7.0)
                .child(top_row);
            if let Some(t) = tip_el {
                wrap = wrap.child(t);
            }
            if self.show_file_list && !files.is_empty() {
                let list_el = match self.list_type {
                    UploadListType::Picture => build_picture_list(
                        cx,
                        &base_key,
                        &files,
                        disabled,
                        focused_uid,
                        &ctrl,
                        controlled,
                        &self.callbacks,
                        self.file_renderer.as_ref(),
                        &self.parts,
                    ),
                    _ => build_text_list(
                        cx,
                        &base_key,
                        &files,
                        disabled,
                        focused_uid,
                        &ctrl,
                        controlled,
                        &self.callbacks,
                        self.file_renderer.as_ref(),
                        &self.parts,
                    ),
                };
                wrap = wrap.child(self.parts.apply_part(UploadPart::List, list_el, theme));
            }
            wrap
        };

        self.parts.apply_part(UploadPart::Root, root, theme)
    }
}

fn build_pick_handler(
    disabled: bool,
    directory: bool,
    dialog_opts: FileDialogOptions,
    ingest: Rc<IngestParams>,
) -> TxHandler {
    TxHandler::from_erased(move |mut sa: StateAccess<'_>, tx: &mut Tx| {
        if disabled {
            tx.live_only();
            return;
        }
        let host = Rc::clone(&ingest.host);
        if directory {
            let ingest_cb = Rc::clone(&ingest);
            host.request_folder(
                HostState::Access(sa.reborrow()),
                &dialog_opts,
                tx,
                Box::new(move |h_state, picked, tx| {
                    let Some(folder) = picked else {
                        tx.live_only();
                        return;
                    };
                    let entries = ingest_cb
                        .host
                        .list_folder_entries(&folder)
                        .unwrap_or_else(|| vec![folder]);
                    match h_state {
                        HostState::Access(s) => ingest_paths(&ingest_cb, s, entries, tx),
                        HostState::Any(_) | HostState::None => tx.live_only(),
                    }
                }),
            );
        } else {
            let ingest_cb = Rc::clone(&ingest);
            host.request_files(
                HostState::Access(sa.reborrow()),
                &dialog_opts,
                tx,
                Box::new(move |h_state, paths, tx| match h_state {
                    HostState::Access(s) => ingest_paths(&ingest_cb, s, paths, tx),
                    HostState::Any(_) | HostState::None => tx.live_only(),
                }),
            );
        }
    })
}

#[allow(clippy::too_many_arguments)]
fn build_dragger(
    cx: &UiCtx,
    base_key: &str,
    disabled: bool,
    drag_over: bool,
    directory: bool,
    custom_content: Option<Slot>,
    accept_exts: Vec<String>,
    pick_handler: TxHandler,
    ctrl: UploadController,
    ingest: Rc<IngestParams>,
) -> El {
    let theme = cx.theme();
    let border_color = if disabled {
        theme.border_color_darker
    } else if drag_over {
        theme.primary.base
    } else {
        theme.border_color
    };
    let bg = if disabled {
        theme.disabled_bg_color
    } else if drag_over {
        theme.primary.light_9
    } else {
        theme.fill_color_blank
    };
    let bw = if drag_over && !disabled { 2.0 } else { 1.0 };

    let content = match custom_content {
        Some(slot) => slot.render_el(cx),
        None => {
            let primary_color = if disabled {
                theme.disabled_text_color
            } else {
                theme.primary.base
            };
            let lead_text = if directory {
                "Drop directory here or "
            } else {
                "Drop file here or "
            };
            col()
                .w_full()
                .center()
                .gap(16.0)
                .child(
                    ElIcon::new(&UPLOAD_FILLED)
                        .size(DRAGGER_ICON_SIZE)
                        .color(theme.text_color_placeholder)
                        .build(cx),
                )
                .child(
                    row()
                        .flex_wrap()
                        .center()
                        .child(
                            text(lead_text)
                                .font(theme.font_base())
                                .color(if disabled {
                                    theme.text_color_placeholder
                                } else {
                                    theme.text_color_regular
                                }),
                        )
                        .child(
                            text("click to upload")
                                .font(theme.font_base())
                                .color(primary_color),
                        ),
                )
        }
    };

    let mut zone = col()
        .key(format!("{base_key}/dragger"))
        .w_full()
        .min_w(0.0)
        .py(if drag_over && !disabled {
            DRAGGER_PADDING_Y - 1.0
        } else {
            DRAGGER_PADDING_Y
        })
        .px(if drag_over && !disabled {
            DRAGGER_PADDING_X - 1.0
        } else {
            DRAGGER_PADDING_X
        })
        .center()
        .radius(UPLOAD_RADIUS)
        .fill(bg)
        .border(bw, border_color)
        .border_dash(4.0, 3.0)
        .clip_x()
        .clip_y()
        .role("button")
        .label(if directory {
            "Drop directory here or click to upload"
        } else {
            "Drop file here or click to upload"
        })
        .focusable(!disabled)
        .keyboard_focus_only()
        .press_on_return();

    if disabled {
        zone = zone
            .disabled(true)
            .aria_disabled(true)
            .cursor(Cursor::NotAllowed);
    } else {
        zone = zone
            .cursor(Cursor::Pointer)
            .hover_border(theme.primary.base)
            .focus_ring(2.0, 1.0, theme.primary.light_5)
            .on_press(pick_handler);
    }

    let zone = zone.child(content);
    if disabled {
        return zone;
    }

    let ctrl_hover = ctrl.clone();
    cx.host().attach_file_drop(
        zone,
        FileDropHooks {
            accept_extensions: accept_exts,
            on_drop: Rc::new(move |h_state, paths, tx| {
                ctrl.set_drag_over(false);
                match h_state {
                    HostState::Access(s) => ingest_paths(&ingest, s, paths.to_vec(), tx),
                    HostState::Any(_) | HostState::None => tx.live_only(),
                }
            }),
            on_rejected: None,
            on_hover: Some(Rc::new(move |_, over, tx| {
                if !ctrl_hover.set_drag_over(over) {
                    tx.live_only();
                }
            })),
            on_rejected_hover: None,
        },
    )
}

fn build_picture_card_trigger(
    cx: &UiCtx,
    key: &str,
    size: f32,
    disabled: bool,
    custom_trigger: Option<Slot>,
    pick_handler: TxHandler,
) -> El {
    let theme = cx.theme();
    let mut card = el()
        .key(key.to_owned())
        .w(size)
        .h(size)
        .shrink_by(0.0)
        .center()
        .radius(UPLOAD_RADIUS)
        .fill(if disabled {
            theme.disabled_bg_color
        } else {
            theme.fill_color_lighter
        })
        .border(1.0, theme.border_color_darker)
        .border_dash(4.0, 3.0)
        .role("button")
        .label(cx.locale().upload.continue_text.clone())
        .focusable(!disabled)
        .keyboard_focus_only()
        .press_on_return();

    if disabled {
        card = card
            .disabled(true)
            .aria_disabled(true)
            .cursor(Cursor::NotAllowed);
    } else {
        card = card
            .hover_group_pointer()
            .hover_border(theme.primary.base)
            .focus_ring(2.0, 1.0, theme.primary.light_5)
            .cursor(Cursor::Pointer)
            .on_press(pick_handler);
    }

    let inner = match custom_trigger {
        Some(slot) => slot.render_el(cx),
        None => {
            let mut icon = ElIcon::new(&PLUS)
                .size(28.0)
                .color(if disabled {
                    theme.text_color_disabled
                } else {
                    theme.text_color_secondary
                });
            if !disabled {
                icon = icon.group_color(theme.primary.base);
            }
            icon.build(cx)
        }
    };

    card.child(inner)
}

fn build_success_corner_badge(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let tri = Shape::new()
        .view_box(CORNER_BADGE_SIZE, CORNER_BADGE_SIZE)
        .fill(
            [
                [0.0, 0.0],
                [CORNER_BADGE_SIZE, 0.0],
                [CORNER_BADGE_SIZE, CORNER_BADGE_SIZE],
            ],
            theme.success.base,
        );
    el()
        .w(CORNER_BADGE_SIZE)
        .h(CORNER_BADGE_SIZE)
        .pin(None, Some(0.0), Some(0.0), None)
        .inert()
        .group_opacity(1.0, 0.0)
        .shape(tri)
        .child(
            el()
                .pin(None, Some(3.0), Some(3.0), None)
                .child(
                    ElIcon::new(&CHECK)
                        .size(CORNER_CHECK_SIZE)
                        .color(Color::WHITE)
                        .build(cx),
                ),
        )
}

fn build_delete_key_handler(
    ctrl: UploadController,
    uid: u64,
    disabled: bool,
    controlled: bool,
    callbacks: UploadCallbacks,
) -> KeyHandler {
    KeyHandler::from_erased(move |sa: StateAccess<'_>, ev: &KeyEvent, tx: &mut Tx| {
        if disabled {
            return false;
        }
        if matches!(ev.key, Key::Delete | Key::Backspace) {
            remove_file_by_uid(&ctrl, uid, controlled, &callbacks, sa, tx);
            return true;
        }
        false
    })
}

fn build_progress_line(percentage: f32, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let frac = (percentage / 100.0).clamp(0.0, 1.0);
    el()
        .w_full()
        .h(2.0)
        .radius(1.0)
        .fill(theme.fill_color_light)
        .clip_x()
        .child(
            el()
                .w_frac(frac)
                .h(2.0)
                .radius(1.0)
                .fill(theme.primary.base),
        )
}

#[allow(clippy::too_many_arguments)]
fn build_text_list(
    cx: &UiCtx,
    base_key: &str,
    files: &[UploadFile],
    disabled: bool,
    focused_uid: Option<u64>,
    ctrl: &UploadController,
    controlled: bool,
    callbacks: &UploadCallbacks,
    file_renderer: Option<&UploadFileRenderer>,
    parts: &PartModifiers<UploadPart>,
) -> El {
    let theme = cx.theme();
    let locale = cx.locale();
    let mut list = col().key(format!("{base_key}/list")).w_full().min_w(0.0).gap(5.0);

    for (idx, file) in files.iter().enumerate() {
        if let Some(renderer) = file_renderer {
            let custom = el()
                .key(format!("{base_key}/item/{}", file.uid))
                .w_full()
                .min_w(0.0)
                .child(renderer(file, idx, cx));
            list = list.child(parts.apply_part(UploadPart::Item, custom, theme));
            continue;
        }

        let uid = file.uid;
        let is_success = file.status == UploadStatus::Success;
        let is_fail = file.status == UploadStatus::Fail;
        let is_uploading = file.status == UploadStatus::Uploading;
        let is_focused = focused_uid == Some(uid);

        let name_color = if is_fail {
            theme.danger.base
        } else {
            theme.text_color_regular
        };

        let mut name_btn = row()
            .key(format!("{base_key}/item/{uid}/name"))
            .grow(1.0)
            .min_w(0.0)
            .center_y()
            .gap(6.0)
            .cursor(if disabled {
                Cursor::NotAllowed
            } else {
                Cursor::Pointer
            })
            .child(
                ElIcon::new(&DOCUMENT)
                    .size(14.0)
                    .color(if is_fail {
                        theme.danger.base
                    } else {
                        theme.text_color_secondary
                    })
                    .build(cx),
            )
            .child(
                text(file.name.clone())
                    .grow(1.0)
                    .min_w(0.0)
                    .truncate()
                    .shrink_by(0.0)
                    .clip_x()
                    .font(theme.font_base())
                    .color(name_color)
                    .group_color(if disabled {
                        name_color
                    } else {
                        theme.primary.base
                    }),
            );

        if let Some(on_preview) = callbacks.on_preview.clone() {
            let f_clone = file.clone();
            name_btn = name_btn.on_press(TxHandler::from_erased(move |sa, tx| {
                on_preview(sa, &f_clone, tx);
            }));
        }

        let mut right_actions = row().shrink_by(0.0).center_y().gap(6.0);
        if is_focused && is_success && !disabled {
            right_actions = right_actions.child(
                text(locale.upload.delete_tip.clone())
                    .font(theme.font_extra_small())
                    .color(theme.primary.base),
            );
        }

        if is_success {
            right_actions = right_actions.child(
                el().group_opacity(1.0, if disabled { 1.0 } else { 0.0 }).child(
                    ElIcon::new(&CIRCLE_CHECK)
                        .size(14.0)
                        .color(theme.success.base)
                        .build(cx),
                ),
            );
        } else if is_fail {
            right_actions = right_actions.child(
                ElIcon::new(&CIRCLE_CLOSE)
                    .size(14.0)
                    .color(theme.danger.base)
                    .build(cx),
            );
        }

        if !disabled {
            let ctrl_rm = ctrl.clone();
            let cb_rm = callbacks.clone();
            let close_btn = CloseIconButton::new()
                .key(format!("{base_key}/item/{uid}/remove"))
                .label(locale.upload.delete.clone())
                .size(20.0)
                .icon_size(12.0)
                .icon_color(theme.text_color_regular)
                .hover_icon_color(theme.primary.base)
                .no_hover_fill()
                .on_press(TxHandler::from_erased(move |sa, tx| {
                    remove_file_by_uid(&ctrl_rm, uid, controlled, &cb_rm, sa, tx);
                }))
                .build(cx);
            right_actions = right_actions.child(
                el().group_opacity(if is_focused { 1.0 } else { 0.0 }, 1.0)
                    .child(close_btn),
            );
        }

        let mut item = col()
            .key(format!("{base_key}/item/{uid}"))
            .w_full()
            .min_w(0.0)
            .px(4.0)
            .py(3.0)
            .gap(4.0)
            .radius(LIST_ITEM_RADIUS)
            .role("button")
            .label(file.name.clone())
            .focusable(!disabled)
            .keyboard_focus_only()
            .hover_group_pointer()
            .hover_fill(theme.fill_color_light)
            .on_key_handler(build_delete_key_handler(
                ctrl.clone(),
                uid,
                disabled,
                controlled,
                callbacks.clone(),
            ))
            .child(
                row()
                    .w_full()
                    .min_w(0.0)
                    .center_y()
                    .gap(8.0)
                    .child(name_btn)
                    .child(right_actions),
            );

        if is_uploading {
            item = item.child(build_progress_line(file.percentage, cx));
        }

        list = list.child(parts.apply_part(UploadPart::Item, item, theme));
    }

    list
}

fn build_thumbnail_box(
    cx: &UiCtx,
    base_key: &str,
    file: &UploadFile,
    width: f32,
    height: f32,
    radius: f32,
    icon_size: f32,
) -> El {
    let theme = cx.theme();
    let cached = cx
        .store()
        .read_with(cx.scope(), &thumbs_store_key(base_key), |cache: &UploadThumbCache| {
            cache.get(file.uid).cloned()
        })
        .flatten();
    let box_el = el()
        .w(width)
        .h(height)
        .shrink_by(0.0)
        .center()
        .radius(radius)
        .fill(theme.fill_color_lighter)
        .clip_x()
        .clip_y();
    if let Some(px) = cached {
        box_el.pixels_fit(&px, SurfaceFit::Fit)
    } else {
        box_el.child(
            ElIcon::new(&PICTURE)
                .size(icon_size)
                .color(theme.text_color_placeholder)
                .build(cx),
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn build_picture_list(
    cx: &UiCtx,
    base_key: &str,
    files: &[UploadFile],
    disabled: bool,
    _focused_uid: Option<u64>,
    ctrl: &UploadController,
    controlled: bool,
    callbacks: &UploadCallbacks,
    file_renderer: Option<&UploadFileRenderer>,
    parts: &PartModifiers<UploadPart>,
) -> El {
    let theme = cx.theme();
    let locale = cx.locale();
    let mut list = col().key(format!("{base_key}/list")).w_full().min_w(0.0).gap(10.0);

    for (idx, file) in files.iter().enumerate() {
        if let Some(renderer) = file_renderer {
            let custom = el()
                .key(format!("{base_key}/item/{}", file.uid))
                .w_full()
                .min_w(0.0)
                .child(renderer(file, idx, cx));
            list = list.child(parts.apply_part(UploadPart::Item, custom, theme));
            continue;
        }

        let uid = file.uid;
        let is_success = file.status == UploadStatus::Success;
        let is_uploading = file.status == UploadStatus::Uploading;

        let thumb = build_thumbnail_box(
            cx,
            base_key,
            file,
            PICTURE_THUMB_SIZE,
            PICTURE_THUMB_SIZE,
            LIST_ITEM_RADIUS,
            24.0,
        );

        let mut info = col()
            .grow(1.0)
            .min_w(0.0)
            .gap(4.0)
            .child(
                text(file.name.clone())
                    .w_full()
                    .min_w(0.0)
                    .truncate()
                    .shrink_by(0.0)
                    .clip_x()
                    .font(theme.font_base())
                    .color(theme.text_color_regular)
                    .group_color(if disabled {
                        theme.text_color_regular
                    } else {
                        theme.primary.base
                    }),
            );
        if is_uploading {
            info = info.child(build_progress_line(file.percentage, cx));
        }

        let mut content_row = row()
            .w_full()
            .min_w(0.0)
            .center_y()
            .gap(12.0)
            .child(thumb)
            .child(info);

        if let Some(on_preview) = callbacks.on_preview.clone() {
            let f_clone = file.clone();
            content_row = content_row
                .cursor(Cursor::Pointer)
                .on_press(TxHandler::from_erased(move |sa, tx| {
                    on_preview(sa, &f_clone, tx);
                }));
        }

        let mut card = el()
            .key(format!("{base_key}/item/{uid}"))
            .w_full()
            .min_w(0.0)
            .padding(10.0)
            .radius(UPLOAD_RADIUS)
            .fill(theme.fill_color_blank)
            .border(1.0, theme.border_color)
            .clip_x()
            .clip_y()
            .role("button")
            .label(file.name.clone())
            .focusable(!disabled)
            .keyboard_focus_only()
            .hover_group_pointer()
            .on_key_handler(build_delete_key_handler(
                ctrl.clone(),
                uid,
                disabled,
                controlled,
                callbacks.clone(),
            ))
            .child(content_row);

        if is_success {
            card = card.child(build_success_corner_badge(cx));
        }

        if !disabled {
            let ctrl_rm = ctrl.clone();
            let cb_rm = callbacks.clone();
            let close_btn = CloseIconButton::new()
                .key(format!("{base_key}/item/{uid}/remove"))
                .label(locale.upload.delete.clone())
                .size(20.0)
                .icon_size(12.0)
                .icon_color(theme.text_color_regular)
                .hover_icon_color(theme.primary.base)
                .no_hover_fill()
                .on_press(TxHandler::from_erased(move |sa, tx| {
                    remove_file_by_uid(&ctrl_rm, uid, controlled, &cb_rm, sa, tx);
                }))
                .build(cx);
            card = card.child(
                el().pin(None, Some(5.0), Some(5.0), None)
                    .group_opacity(0.0, 1.0)
                    .child(close_btn),
            );
        }

        list = list.child(parts.apply_part(UploadPart::Item, card, theme));
    }

    list
}

#[allow(clippy::too_many_arguments)]
fn build_picture_card_item(
    cx: &UiCtx,
    base_key: &str,
    file: &UploadFile,
    idx: usize,
    size: f32,
    disabled: bool,
    ctrl: &UploadController,
    controlled: bool,
    callbacks: &UploadCallbacks,
    file_renderer: Option<&UploadFileRenderer>,
) -> El {
    let theme = cx.theme();
    let locale = cx.locale();
    let uid = file.uid;

    if let Some(renderer) = file_renderer {
        return el()
            .key(format!("{base_key}/item/{uid}"))
            .w(size)
            .h(size)
            .shrink_by(0.0)
            .radius(UPLOAD_RADIUS)
            .fill(theme.fill_color_blank)
            .border(1.0, theme.border_color)
            .clip_x()
            .clip_y()
            .child(renderer(file, idx, cx));
    }

    let is_uploading = file.status == UploadStatus::Uploading;
    let is_success = file.status == UploadStatus::Success;

    let mut card = el()
        .key(format!("{base_key}/item/{uid}"))
        .w(size)
        .h(size)
        .shrink_by(0.0)
        .center()
        .radius(UPLOAD_RADIUS)
        .fill(theme.fill_color_blank)
        .border(1.0, theme.border_color)
        .clip_x()
        .clip_y()
        .role("button")
        .label(file.name.clone())
        .focusable(!disabled)
        .keyboard_focus_only()
        .hover_group_pointer()
        .on_key_handler(build_delete_key_handler(
            ctrl.clone(),
            uid,
            disabled,
            controlled,
            callbacks.clone(),
        ));

    if is_uploading {
        let arc_size = (size - 22.0).max(56.0);
        let pct = file.percentage.clamp(0.0, 100.0);
        card = card.child(
            el().w(arc_size).h(arc_size).center().child(
                build_circular_arc_ctx(
                    cx,
                    CircularArcSpec {
                        size: arc_size,
                        stroke_width: 6.0,
                        start_rad: -std::f32::consts::FRAC_PI_2,
                        sweep_rad: std::f32::consts::TAU,
                        frac: pct / 100.0,
                        success_frac: None,
                        cap: ArcCap::Round,
                        steps: None,
                        trail_color: theme.fill_color_light,
                        active_color: theme.primary.base,
                        success_color: theme.success.base,
                        gradient_stops: None,
                    },
                ),
            ),
        );
        card = card.child(
            el()
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .center()
                .inert()
                .child(
                    text(format!("{}%", pct.round() as u32))
                        .font(theme.font_tabular(theme.font_size_base))
                        .color(theme.text_color_regular),
                ),
        );
        return card;
    }

    let thumb = build_thumbnail_box(cx, base_key, file, size, size, UPLOAD_RADIUS, 32.0);
    card = card.child(thumb);

    if is_success {
        card = card.child(build_success_corner_badge(cx));
    }

    let mut actions = row()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .center()
        .gap(16.0)
        .fill(theme.overlay_color_lighter)
        .group_opacity(0.0, 1.0);

    let f_preview = file.clone();
    let preview_handler = callbacks.on_preview.clone();
    let preview_btn = el()
        .key(format!("{base_key}/item/{uid}/preview"))
        .w(28.0)
        .h(28.0)
        .center()
        .role("button")
        .label(locale.upload.preview.clone())
        .focusable(!disabled)
        .keyboard_focus_only()
        .cursor(Cursor::Pointer)
        .on_press(TxHandler::from_erased(move |sa, tx| {
            if let Some(cb) = &preview_handler {
                cb(sa, &f_preview, tx);
            } else {
                tx.live_only();
            }
        }))
        .child(
            ElIcon::new(&ZOOM_IN)
                .size(20.0)
                .color(Color::WHITE)
                .build(cx),
        );
    actions = actions.child(preview_btn);

    if !disabled {
        let ctrl_rm = ctrl.clone();
        let cb_rm = callbacks.clone();
        let del_btn = el()
            .key(format!("{base_key}/item/{uid}/delete"))
            .w(28.0)
            .h(28.0)
            .center()
            .role("button")
            .label(locale.upload.delete.clone())
            .focusable(true)
            .keyboard_focus_only()
            .cursor(Cursor::Pointer)
            .on_press(TxHandler::from_erased(move |sa, tx| {
                remove_file_by_uid(&ctrl_rm, uid, controlled, &cb_rm, sa, tx);
            }))
            .child(
                ElIcon::new(&DELETE)
                    .size(20.0)
                    .color(Color::WHITE)
                    .build(cx),
            );
        actions = actions.child(del_btn);
    }

    card.child(actions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ep_primitives::context::FieldScope;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::locale::ElLocale;
    use ep_tokens::theme::ThemeConfig;

    #[derive(Default)]
    struct TestState {
        changes: Vec<String>,
        successes: Vec<String>,
        removes: Vec<String>,
        previews: Vec<String>,
        exceeds: Vec<(usize, usize)>,
        allow_remove: bool,
    }

    #[test]
    fn accept_filter_parsing_handles_extensions_and_mimes() {
        let exts = parse_accept_extensions(".jpg, .PNG, image/jpeg, image/png, application/pdf, */*");
        assert_eq!(exts, vec!["jpg", "png", "jpeg", "pdf"]);
        let img = parse_accept_extensions("image/*");
        assert!(img.contains(&"png".to_owned()));
        assert!(img.contains(&"webp".to_owned()));
        assert!(parse_accept_extensions("").is_empty());
    }

    #[test]
    fn pick_files_via_headless_host_populates_store_and_emits_callbacks() {
        let mut h = RuneTestHarness::new(
            TestState::default(),
            |_, cx| {
                Upload::new()
                    .key("u1")
                    .multiple(true)
                    .accept(".pdf,.png")
                    .dialog_title("Pick attachments")
                    .on_change(|s: &mut TestState, f, _| s.changes.push(f.name.clone()))
                    .on_success(|s: &mut TestState, f, _| s.successes.push(f.name.clone()))
                    .build(cx)
            },
            (640.0, 480.0),
        );
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();

        h.host().push_files(["/docs/spec.pdf", "/assets/logo.png"]);
        h.click_key("u1/trigger");
        h.pump_until_idle(1.0 / 60.0, 30);

        let reqs = h.host().dialog_requests();
        assert_eq!(reqs.len(), 1);
        assert!(reqs[0].multiple);
        assert_eq!(reqs[0].title.as_deref(), Some("Pick attachments"));
        assert_eq!(reqs[0].filters.len(), 1);
        assert_eq!(reqs[0].filters[0].extensions, vec!["pdf", "png"]);

        let ctrl = UploadController::new(h.store(), "", "u1");
        let files = ctrl.files();
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].name, "spec.pdf");
        assert_eq!(files[0].status, UploadStatus::Success);
        assert_eq!(files[1].name, "logo.png");
        assert_eq!(h.state().changes, vec!["spec.pdf", "logo.png"]);
        assert_eq!(h.state().successes, vec!["spec.pdf", "logo.png"]);
        h.assert_no_sticky_mouse_focus();
        h.assert_no_duplicate_keys();
    }

    #[test]
    fn limit_blocks_excess_and_fires_on_exceed() {
        let mut h = RuneTestHarness::new(
            TestState::default(),
            |_, cx| {
                Upload::new()
                    .key("u-limit")
                    .multiple(true)
                    .limit(2)
                    .on_exceed(|s: &mut TestState, incoming, existing| {
                        s.exceeds.push((incoming.len(), existing.len()));
                    })
                    .build(cx)
            },
            (640.0, 480.0),
        );

        h.host().push_files(["/a.txt", "/b.txt", "/c.txt"]);
        h.click_key("u-limit/trigger");
        assert_eq!(h.state().exceeds, vec![(3, 0)]);
        assert_eq!(UploadController::new(h.store(), "", "u-limit").files().len(), 0);

        h.host().push_files(["/a.txt"]);
        h.click_key("u-limit/trigger");
        assert_eq!(UploadController::new(h.store(), "", "u-limit").files().len(), 1);

        h.host().push_files(["/b.txt", "/c.txt"]);
        h.click_key("u-limit/trigger");
        assert_eq!(h.state().exceeds, vec![(3, 0), (2, 1)]);
        assert_eq!(UploadController::new(h.store(), "", "u-limit").files().len(), 1);
    }

    #[test]
    fn remove_respects_before_remove_and_manual_submit_transitions_ready() {
        let mut h = RuneTestHarness::new(
            TestState {
                allow_remove: false,
                ..Default::default()
            },
            |s, cx| {
                let allow = s.allow_remove;
                Upload::new()
                    .key("u-man")
                    .auto_upload(false)
                    .before_remove(move |_, _| allow)
                    .on_remove(|st: &mut TestState, f, _| st.removes.push(f.name.clone()))
                    .build(cx)
            },
            (640.0, 480.0),
        );

        h.host().push_files(["/draft.md"]);
        h.click_key("u-man/trigger");
        let ctrl = UploadController::new(h.store(), "", "u-man");
        assert_eq!(ctrl.files().len(), 1);
        assert_eq!(ctrl.files()[0].status, UploadStatus::Ready);
        let uid = ctrl.files()[0].uid;

        // Blocked by before_remove returning false.
        h.click_key(&format!("u-man/item/{uid}/remove"));
        assert_eq!(ctrl.files().len(), 1);
        assert!(h.state().removes.is_empty());

        // Submit transitions Ready -> Success.
        assert_eq!(ctrl.submit(), 1);
        assert_eq!(ctrl.files()[0].status, UploadStatus::Success);
        assert_eq!(ctrl.files()[0].percentage, 100.0);

        // Allow removal and click remove.
        h.state_mut().allow_remove = true;
        h.pump_rendered_frames(1, 1.0 / 60.0);
        h.click_key(&format!("u-man/item/{uid}/remove"));
        assert!(ctrl.files().is_empty());
        assert_eq!(h.state().removes, vec!["draft.md"]);
    }

    #[test]
    fn disabled_and_field_scope_block_pick_and_remove() {
        let mut h = RuneTestHarness::new(
            (),
            |_, cx| {
                let scoped = cx.with_field_context(FieldScope {
                    disabled: true,
                    ..Default::default()
                });
                Upload::new()
                    .key("u-dis")
                    .default_file_list(vec![UploadFile::new("locked.png").uid(42)])
                    .build(&scoped)
            },
            (640.0, 480.0),
        );
        h.host().push_files(["/blocked.png"]);
        h.click_key("u-dis/trigger");
        assert!(h.host().dialog_requests().is_empty());
        assert_eq!(UploadController::new(h.store(), "", "u-dis").files().len(), 1);
    }

    #[test]
    fn list_types_drag_locale_and_zero_fps_idle() {
        let mut h = RuneTestHarness::with_config(
            (),
            |_, cx| {
                col()
                    .key("u-root")
                    .gap(16.0)
                    .child(
                        Upload::new()
                            .key("u-drag")
                            .drag(true)
                            .multiple(true)
                            .build(cx),
                    )
                    .child(
                        Upload::new()
                            .key("u-pic")
                            .list_type(UploadListType::Picture)
                            .default_file_list(vec![
                                UploadFile::new("a.png").uid(1).size(2048),
                                UploadFile::new("b.png")
                                    .uid(2)
                                    .status(UploadStatus::Uploading)
                                    .percentage(45.0),
                            ])
                            .build(cx),
                    )
                    .child(
                        Upload::new()
                            .key("u-wall")
                            .list_type(UploadListType::PictureCard)
                            .default_file_list(vec![UploadFile::new("c.jpg").uid(3)])
                            .build(cx),
                    )
            },
            (800.0, 600.0),
            ThemeConfig::default(),
            ElLocale::en_us(),
        );
        h.enable_key_warnings();
        h.assert_no_duplicate_keys();

        // Lazy locale labels resolve from `cx.locale().upload`.
        let en_del = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("u-wall/item/3/delete"))
            .and_then(|e| e.label);
        assert_eq!(en_del.as_deref(), Some("Delete"));

        h.set_locale(ElLocale::zh_cn());
        let zh_del = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("u-wall/item/3/delete"))
            .and_then(|e| e.label);
        assert_eq!(zh_del.as_deref(), Some("删除"));

        // Default upload trigger resolves `continue_text` lazily across en-US and zh-CN.
        let mut h_loc = RuneTestHarness::with_config(
            TestState::default(),
            |_, cx| Upload::new().key("u-loc").build(cx),
            (400.0, 200.0),
            ThemeConfig::default(),
            ElLocale::en_us(),
        );
        let en_btn = h_loc
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("u-loc/trigger"))
            .and_then(|e| e.label);
        assert_eq!(en_btn.as_deref(), Some("Continue"));
        h_loc.set_locale(ElLocale::zh_cn());
        let zh_btn = h_loc
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("u-loc/trigger"))
            .and_then(|e| e.label);
        assert_eq!(zh_btn.as_deref(), Some("继续上传"));

        // Dragger click routes through host.pick_files.
        h.host().push_files(["/dropped.txt"]);
        h.click_key("u-drag/dragger");
        assert_eq!(UploadController::new(h.store(), "", "u-drag").files().len(), 1);

        // Strictly 0 FPS idle after interaction settles.
        h.runtime_mut().pointer_leave();
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(!h.animating());
        assert!(h.next_wake().is_none());
    }

    #[test]
    fn preview_callback_fires_in_picture_card() {
        let mut h = RuneTestHarness::new(
            TestState::default(),
            |_, cx| {
                Upload::new()
                    .key("u-prev")
                    .list_type(UploadListType::PictureCard)
                    .default_file_list(vec![UploadFile::new("photo.jpg").uid(7)])
                    .on_preview(|s: &mut TestState, f| s.previews.push(f.name.clone()))
                    .build(cx)
            },
            (640.0, 480.0),
        );
        h.click_key("u-prev/item/7/preview");
        assert_eq!(h.state().previews, vec!["photo.jpg"]);
    }
}
