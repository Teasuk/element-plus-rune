//! Interactive Element Plus `2.14.10` `Image` & `ImageViewer` documentation page.
//!
//! Mirrors all 9 official `.ref/element-plus/docs/examples/image/*.vue` demos:
//! - `basic-usage`, `placeholder`, `load-failed`, `lazy-load`, `image-preview`,
//!   `manually-preview`, `custom-progress`, `custom-toolbar`, `viewer-placeholder`.
//!
//! Generates crisp procedural offline RGBA [`Pixels`] scenic artworks cached inside the
//! instance-isolated `WidgetStore` so the gallery runs offline with zero network fetch.

use std::rc::Rc;

use element_plus_rune::basic::{Button, ButtonType, Scrollbar};
use element_plus_rune::data::image::{
    Image, ImageFit, ImageHandle, ImageLoadState, ImageResolver, ImageSource, ImageViewer,
    ImageViewerAction, ImageViewerActionOptions,
};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{Color, Cursor, El, Pixels, TxHandler, col, el, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const STORE_SCOPE: &str = "ep-doc-image";
const KEY_ASSETS: &str = "assets-cache";
const KEY_PLACEHOLDER_STATE: &str = "placeholder-state";
const KEY_FAIL_VIEWER_OPEN: &str = "fail-viewer-open";
const KEY_MANUAL_VIEWER_OPEN: &str = "manual-viewer-open";
const KEY_DOWNLOAD_LOG: &str = "custom-toolbar-download";
const KEY_VIEWER_PH_LOADING: &str = "viewer-ph-loading";
const KEY_LAZY_GEN: &str = "lazy-reset-gen";

const SAMPLE_URLS: [&str; 7] = [
    "gallery://alpine-sunrise",
    "gallery://emerald-valley",
    "gallery://ocean-cove",
    "gallery://desert-dunes",
    "gallery://twilight-aurora",
    "gallery://sakura-morning",
    "gallery://sunset-skyline",
];

const ERROR_SRC_URL: &str = "https://errorSrc";

#[derive(Clone)]
struct ProceduralAssets {
    scenes: Vec<Pixels>,
}

impl ProceduralAssets {
    fn get_or_build(cx: &UiCtx) -> Self {
        cx.store()
            .get_or_insert_with(STORE_SCOPE, KEY_ASSETS, || Self {
                scenes: (0..SAMPLE_URLS.len())
                    .map(|idx| render_scenic_preview(idx, 360, 240))
                    .collect(),
            })
    }

    fn scene(&self, index: usize) -> Pixels {
        self.scenes[index % self.scenes.len()].clone()
    }

    fn resolver(&self) -> ImageResolver {
        let assets = self.clone();
        Rc::new(move |url: &str| {
            if url.contains("errorSrc") || url.is_empty() {
                return ImageLoadState::Error;
            }
            if let Some(idx) = SAMPLE_URLS.iter().position(|u| url.starts_with(u)) {
                return ImageLoadState::Loaded(assets.scene(idx));
            }
            ImageLoadState::Loading
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PlaceholderDemoState {
    loading: bool,
    reload_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DownloadLogState {
    last_downloaded: Option<String>,
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "图片容器与全屏预览查看器，完整对齐 Element Plus 2.14.10 的 5 种 fit 填充模式、占位与加载失败回退、懒加载、缩放/旋转/拖拽平移与自定义工具栏。"
    } else {
        "Image container and fullscreen preview viewer matching Element Plus 2.14.10 fit modes, placeholder/error fallbacks, lazy loading, zoom/rotate/pan controls, and custom toolbars."
    };

    col()
        .key("ep-doc-image")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "img-demo-basic-usage",
            if is_zh {
                "基础用法 (basic-usage)"
            } else {
                "Basic usage"
            },
            "Indicate how the image fits its 100×100 container across `fill`, `contain`, `cover`, `none`, and `scale-down`.",
            build_basic_usage(cx),
            cx,
        ))
        .child(demo_card(
            "img-demo-placeholder",
            if is_zh {
                "占位内容 (placeholder)"
            } else {
                "Placeholder"
            },
            "Default muted placeholder and custom `Loading...` slot. Toggle Reload to simulate loading and finish back to the image.",
            build_placeholder(cx),
            cx,
        ))
        .child(demo_card(
            "img-demo-load-failed",
            if is_zh {
                "加载失败 (load-failed)"
            } else {
                "Load failed"
            },
            "Empty source uses lazy `cx.locale().image.error`, custom `#error` icon slot, and `#viewer-error` slot for broken preview items.",
            build_load_failed(cx),
            cx,
        ))
        .child(demo_card(
            "img-demo-lazy-load",
            if is_zh {
                "懒加载 (lazy-load)"
            } else {
                "Lazy load"
            },
            "Scroll inside the 400px container to reveal deferred images on demand, or reset to replay lazy placeholders.",
            build_lazy_load(cx),
            cx,
        ))
        .child(demo_card(
            "img-demo-image-preview",
            if is_zh {
                "大图预览 (image-preview)"
            } else {
                "Image preview"
            },
            "Click the thumbnail to open the modal `ImageViewer` at `initial_index = 4` with progress indicator, zoom (0.2×–7×), rotate, Original mode, pan drag, and Escape close.",
            build_image_preview(cx),
            cx,
        ))
        .child(demo_card(
            "img-demo-manually-preview",
            if is_zh {
                "手动开启预览 (manually-preview)"
            } else {
                "Manually open preview"
            },
            "Trigger the embedded viewer via `ImageHandle::show_preview`, or open a controlled standalone `ImageViewer` directly.",
            build_manually_preview(cx),
            cx,
        ))
        .child(demo_card(
            "img-demo-custom-progress",
            if is_zh {
                "自定义进度内容 (custom-progress)"
            } else {
                "Custom progress"
            },
            "Override the viewer progress counter via `progress_slot` to display `activeIndex + 1 - total`.",
            build_custom_progress(cx),
            cx,
        ))
        .child(demo_card(
            "img-demo-custom-toolbar",
            if is_zh {
                "自定义工具栏 (custom-toolbar)"
            } else {
                "Custom toolbar"
            },
            "Compose custom toolbar actions using `ImageViewerToolbarCtx` (prev, next, jump to last, custom 2× zoom, 180° rotate, reset, download).",
            build_custom_toolbar(cx),
            cx,
        ))
        .child(demo_card(
            "img-demo-viewer-placeholder",
            if is_zh {
                "预览占位内容 (viewer-placeholder)"
            } else {
                "Viewer placeholder"
            },
            "Display a custom spinning loading placeholder inside the fullscreen viewer while images are loading.",
            build_viewer_placeholder(cx),
            cx,
        ))
        .child(api_table("Image Attributes & Slots", IMAGE_API_ROWS, cx))
        .child(api_table("ImageViewer Attributes & Slots", IMAGE_VIEWER_API_ROWS, cx))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic-usage" => build_basic_usage(cx),
        "placeholder" => build_placeholder(cx),
        "load-failed" => build_load_failed(cx),
        "lazy-load" => build_lazy_load(cx),
        "image-preview" => build_image_preview(cx),
        "manually-preview" => build_manually_preview(cx),
        "custom-progress" => build_custom_progress(cx),
        "custom-toolbar" => build_custom_toolbar(cx),
        "viewer-placeholder" => build_viewer_placeholder(cx),
        _ => return None,
    })
}

fn build_basic_usage(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let assets = ProceduralAssets::get_or_build(cx);
    let px = assets.scene(0);
    let fits = [
        (ImageFit::Fill, "fill"),
        (ImageFit::Contain, "contain"),
        (ImageFit::Cover, "cover"),
        (ImageFit::None, "none"),
        (ImageFit::ScaleDown, "scale-down"),
    ];

    row()
        .w_full()
        .flex_wrap()
        .children(fits.into_iter().enumerate().map(|(idx, (fit, lbl))| {
            let mut block = col()
                .key(format!("img-fit-block-{lbl}"))
                .w(160.0)
                .py(20.0)
                .gap(16.0)
                .center()
                .child(
                    text(lbl)
                        .font(theme.font_sm())
                        .color(theme.text_color_secondary),
                )
                .child(
                    Image::new()
                        .key(format!("img-fit-{lbl}"))
                        .size(100.0, 100.0)
                        .fit(fit)
                        .pixels(px.clone())
                        .alt(lbl)
                        .radius(theme.border_radius_base)
                        .build(cx),
                );
            if idx + 1 < 5 {
                block = block.border_sides([0.0, 1.0, 0.0, 0.0], theme.border_color);
            }
            block
        }))
}

fn build_placeholder(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let assets = ProceduralAssets::get_or_build(cx);
    let st = cx.store().get_or_insert_with(
        STORE_SCOPE,
        KEY_PLACEHOLDER_STATE,
        PlaceholderDemoState::default,
    );
    let source = if st.loading {
        ImageSource::Loading
    } else {
        ImageSource::Pixels(assets.scene(1))
    };

    let store_toggle = cx.store().clone();
    let toggle_label = if st.loading {
        if is_zh { "完成加载" } else { "Finish loading" }
    } else if is_zh {
        "重新加载图片"
    } else {
        "Reload images"
    };

    col()
        .w_full()
        .gap(16.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(16.0)
                .child(
                    col()
                        .key("img-ph-default-block")
                        .w(280.0)
                        .max_w_frac(1.0)
                        .gap(12.0)
                        .center()
                        .child(
                            text(if is_zh { "默认" } else { "Default" })
                                .font(theme.font_sm())
                                .color(theme.text_color_secondary),
                        )
                        .child(
                            Image::new()
                                .key("img-ph-default")
                                .size(260.0, 170.0)
                                .fit(ImageFit::Cover)
                                .source(source.clone())
                                .radius(theme.border_radius_base)
                                .build(cx),
                        ),
                )
                .child(
                    col()
                        .key("img-ph-custom-block")
                        .w(280.0)
                        .max_w_frac(1.0)
                        .gap(12.0)
                        .center()
                        .child(
                            text(if is_zh { "自定义" } else { "Custom" })
                                .font(theme.font_sm())
                                .color(theme.text_color_secondary),
                        )
                        .child(
                            Image::new()
                                .key("img-ph-custom")
                                .size(260.0, 170.0)
                                .fit(ImageFit::Cover)
                                .source(source)
                                .radius(theme.border_radius_base)
                                .placeholder(Slot::render(|cx| {
                                    let th = cx.theme();
                                    row()
                                        .gap(6.0)
                                        .center_y()
                                        .child(
                                            ElIcon::new(&icons::LOADING)
                                                .size(16.0)
                                                .color(th.text_color_secondary)
                                                .spin(true)
                                                .build(cx),
                                        )
                                        .child(
                                            text("Loading...")
                                                .font(th.font_base())
                                                .color(th.text_color_secondary),
                                        )
                                }))
                                .build(cx),
                        ),
                ),
        )
        .child(
            row()
                .flex_wrap()
                .gap(10.0)
                .center_y()
                .child(
                    Button::new(toggle_label)
                        .key("img-ph-reload-btn")
                        .button_type(ButtonType::Primary)
                        .plain(true)
                        .on_press_any(move |tx| {
                            store_toggle.update(
                                STORE_SCOPE,
                                KEY_PLACEHOLDER_STATE,
                                PlaceholderDemoState::default,
                                |s| {
                                    s.loading = !s.loading;
                                    if s.loading {
                                        s.reload_count += 1;
                                    }
                                },
                            );
                            tx.instant();
                        })
                        .build(cx),
                )
                .child(
                    text(format!("Reloads: {}", st.reload_count))
                        .font(theme.font_tabular(theme.font_size_small))
                        .color(theme.text_color_secondary),
                ),
        )
}

fn build_load_failed(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let assets = ProceduralAssets::get_or_build(cx);
    let resolver = assets.resolver();
    let src_list = vec![SAMPLE_URLS[0].to_owned(), ERROR_SRC_URL.to_owned()];
    let ctrl_open = cx.store().get::<bool>(STORE_SCOPE, KEY_FAIL_VIEWER_OPEN).unwrap_or(false);
    let store_open = cx.store().clone();
    let store_close = cx.store().clone();

    fn viewer_err_renderer(active_index: usize, src: &str, cx: &UiCtx) -> El {
        let th = cx.theme();
        col()
            .padding(28.0)
            .gap(10.0)
            .center()
            .radius(th.border_radius_base)
            .fill(th.bg_color_overlay)
            .child(
                ElIcon::new(&icons::PICTURE)
                    .size(36.0)
                    .color(th.text_color_placeholder)
                    .build(cx),
            )
            .child(
                text(format!(
                    "this is viewer-error slot. current index: {active_index}. src: {src}"
                ))
                .font(th.font_sm())
                .color(th.text_color_primary),
            )
    }

    col()
        .w_full()
        .gap(12.0)
        .child(
            row()
                .w_full()
                .flex_wrap()
                .gap(12.0)
                .center_y()
                .child(
                    Image::new()
                        .key("img-err-default")
                        .size(200.0, 140.0)
                        .radius(theme.border_radius_base)
                        .build(cx),
                )
                .child(
                    Image::new()
                        .key("img-err-custom")
                        .size(200.0, 140.0)
                        .radius(theme.border_radius_base)
                        .error(Slot::render(|cx| {
                            let th = cx.theme();
                            ElIcon::new(&icons::PICTURE)
                                .size(30.0)
                                .color(th.text_color_placeholder)
                                .build(cx)
                        }))
                        .build(cx),
                )
                .child(
                    Image::new()
                        .key("img-err-preview")
                        .size(200.0, 140.0)
                        .fit(ImageFit::Cover)
                        .src(SAMPLE_URLS[0])
                        .src_resolver_rc(resolver.clone())
                        .preview_src_list(src_list.clone())
                        .show_progress(true)
                        .hide_on_click_modal(true)
                        .radius(theme.border_radius_base)
                        .viewer_error_slot(viewer_err_renderer)
                        .build(cx),
                )
                .child(
                    Button::new("preview controlled")
                        .key("img-err-ctrl-btn")
                        .button_type(ButtonType::Primary)
                        .plain(true)
                        .on_press_any(move |tx| {
                            store_open.set(STORE_SCOPE, KEY_FAIL_VIEWER_OPEN, true);
                            tx.instant();
                        })
                        .build(cx),
                ),
        )
        .child(
            ImageViewer::new("img-err-ctrl-viewer")
                .open(ctrl_open)
                .url_list(src_list)
                .src_resolver_rc(resolver)
                .show_progress(true)
                .hide_on_click_modal(true)
                .focus_return("img-err-ctrl-btn")
                .viewer_error_slot(viewer_err_renderer)
                .on_close_any(move |tx| {
                    store_close.set(STORE_SCOPE, KEY_FAIL_VIEWER_OPEN, false);
                    tx.instant();
                })
                .build(cx),
        )
}

fn build_lazy_load(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let assets = ProceduralAssets::get_or_build(cx);
    let lazy_gen = cx.store().get::<u64>(STORE_SCOPE, KEY_LAZY_GEN).unwrap_or(0);
    let store_reset = cx.store().clone();

    col()
        .w_full()
        .gap(10.0)
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .center_y()
                .child(
                    Button::new(if is_zh { "重置懒加载" } else { "Reset lazy state" })
                        .key("img-lazy-reset-btn")
                        .size(ComponentSize::Small)
                        .on_press_any(move |tx| {
                            store_reset.update(STORE_SCOPE, KEY_LAZY_GEN, || 0u64, |g| *g += 1);
                            tx.instant();
                        })
                        .build(cx),
                )
                .child(
                    text(if is_zh {
                        "向下滚动容器以触发懒加载"
                    } else {
                        "Scroll down inside the viewport to reveal deferred images"
                    })
                    .font(theme.font_sm())
                    .color(theme.text_color_secondary),
                ),
        )
        .child(
            Scrollbar::new("img-lazy-scroll")
                .height(400.0)
                .child(
                    col()
                        .w_full()
                        .gap(10.0)
                        .padding(8.0)
                        .children((0..SAMPLE_URLS.len()).map(|idx| {
                            Image::new()
                                .key(format!("img-lazy-item-{lazy_gen}-{idx}"))
                                .w_full()
                                .h(200.0)
                                .fit(ImageFit::Cover)
                                .lazy(true)
                                .pixels(assets.scene(idx))
                                .alt(SAMPLE_URLS[idx])
                                .radius(theme.border_radius_base)
                                .placeholder(Slot::render(move |cx| {
                                    let th = cx.theme();
                                    text(format!("Lazy slot #{}", idx + 1))
                                        .font(th.font_sm())
                                        .color(th.text_color_placeholder)
                                }))
                                .build(cx)
                        })),
                )
                .build(cx),
        )
}

fn build_image_preview(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let assets = ProceduralAssets::get_or_build(cx);
    let src_list: Vec<Pixels> = (0..SAMPLE_URLS.len()).map(|i| assets.scene(i)).collect();

    row()
        .gap(16.0)
        .center_y()
        .flex_wrap()
        .child(
            Image::new()
                .key("img-preview-thumb")
                .size(100.0, 100.0)
                .fit(ImageFit::Cover)
                .pixels(assets.scene(0))
                .preview_src_list(src_list)
                .zoom_rate(1.2)
                .min_scale(0.2)
                .max_scale(7.0)
                .initial_index(4)
                .show_progress(true)
                .hide_on_click_modal(true)
                .radius(theme.border_radius_base)
                .build(cx),
        )
        .child(
            text("Click thumbnail to preview (starts at index 4 / 5 of 7, zoom 0.2×–7×).")
                .grow(1.0)
                .min_w(0.0)
                .wrap()
                .font(theme.font_sm())
                .color(theme.text_color_regular),
        )
}

fn build_manually_preview(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let assets = ProceduralAssets::get_or_build(cx);
    let src_list: Vec<Pixels> = (0..SAMPLE_URLS.len()).map(|i| assets.scene(i)).collect();
    let handle = ImageHandle::new("img-manual-target");
    let ctrl_open = cx
        .store()
        .get::<bool>(STORE_SCOPE, KEY_MANUAL_VIEWER_OPEN)
        .unwrap_or(false);

    let store_h = cx.store().clone();
    let scope_h = cx.scope().to_owned();
    let handle_click = handle.clone();
    let store_open = cx.store().clone();
    let store_close = cx.store().clone();

    row()
        .w_full()
        .flex_wrap()
        .gap(32.0)
        .child(
            col()
                .gap(12.0)
                .child(
                    Button::new("openPreview with showPreview method")
                        .key("img-manual-method-btn")
                        .button_type(ButtonType::Primary)
                        .plain(true)
                        .on_press_any(move |tx| {
                            handle_click.show_preview(&store_h, &scope_h, tx);
                        })
                        .build(cx),
                )
                .child(
                    Image::new()
                        .key("img-manual-target")
                        .size(100.0, 100.0)
                        .fit(ImageFit::Cover)
                        .pixels(assets.scene(0))
                        .preview_src_list(src_list.clone())
                        .show_progress(true)
                        .hide_on_click_modal(true)
                        .radius(theme.border_radius_base)
                        .build(cx),
                ),
        )
        .child(
            col()
                .gap(12.0)
                .child(
                    Button::new("preview controlled")
                        .key("img-manual-ctrl-btn")
                        .button_type(ButtonType::Primary)
                        .on_press_any(move |tx| {
                            store_open.set(STORE_SCOPE, KEY_MANUAL_VIEWER_OPEN, true);
                            tx.instant();
                        })
                        .build(cx),
                )
                .child(
                    ImageViewer::new("img-manual-ctrl-viewer")
                        .open(ctrl_open)
                        .url_list(src_list)
                        .show_progress(true)
                        .initial_index(4)
                        .hide_on_click_modal(true)
                        .focus_return("img-manual-ctrl-btn")
                        .on_close_any(move |tx| {
                            store_close.set(STORE_SCOPE, KEY_MANUAL_VIEWER_OPEN, false);
                            tx.instant();
                        })
                        .build(cx),
                ),
        )
}

fn build_custom_progress(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let assets = ProceduralAssets::get_or_build(cx);
    let src_list: Vec<Pixels> = (0..SAMPLE_URLS.len()).map(|i| assets.scene(i)).collect();

    row()
        .gap(16.0)
        .center_y()
        .flex_wrap()
        .child(
            Image::new()
                .key("img-custom-progress-thumb")
                .size(100.0, 100.0)
                .fit(ImageFit::Cover)
                .pixels(assets.scene(2))
                .preview_src_list(src_list)
                .hide_on_click_modal(true)
                .radius(theme.border_radius_base)
                .progress_slot(|active_index, total, cx| {
                    text(format!("{}-{total}", active_index + 1))
                        .font(cx.theme().font_tabular(14.0))
                        .color(Color::WHITE)
                })
                .build(cx),
        )
        .child(
            text("Click thumbnail to inspect custom `activeIndex + 1 - total` progress badge.")
                .grow(1.0)
                .min_w(0.0)
                .wrap()
                .font(theme.font_sm())
                .color(theme.text_color_regular),
        )
}

fn build_custom_toolbar(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let assets = ProceduralAssets::get_or_build(cx);
    let src_list: Vec<Pixels> = (0..SAMPLE_URLS.len()).map(|i| assets.scene(i)).collect();
    let dl = cx
        .store()
        .get_or_insert_with(STORE_SCOPE, KEY_DOWNLOAD_LOG, DownloadLogState::default);
    let store_dl = cx.store().clone();

    let icon_btn = |key: String,
                    label: &'static str,
                    icon: &'static rune::Icon,
                    handler: TxHandler,
                    cx: &UiCtx| {
        el().key(key)
            .role("button")
            .label(label)
            .size(28.0, 28.0)
            .center()
            .radius(4.0)
            .hover_fill(rgba(0xFF, 0xFF, 0xFF, 0.16))
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .press_on_return()
            .on_press(handler)
            .child(ElIcon::new(icon).size(20.0).color(Color::WHITE).build(cx))
    };

    row()
        .gap(16.0)
        .center_y()
        .flex_wrap()
        .child(
            Image::new()
                .key("img-custom-toolbar-thumb")
                .size(100.0, 100.0)
                .fit(ImageFit::Cover)
                .pixels(assets.scene(3))
                .preview_src_list(src_list)
                .show_progress(true)
                .hide_on_click_modal(true)
                .radius(theme.border_radius_base)
                .toolbar_slot(move |tb, cx| {
                    let active = tb.active_index;
                    let last = tb.total.saturating_sub(1);
                    let st_dl = store_dl.clone();
                    row()
                        .gap(12.0)
                        .center_y()
                        .child(icon_btn(
                            "img-ctb-prev".into(),
                            "Previous",
                            &icons::BACK,
                            tb.prev(),
                            cx,
                        ))
                        .child(icon_btn(
                            "img-ctb-next".into(),
                            "Next",
                            &icons::RIGHT,
                            tb.next(),
                            cx,
                        ))
                        .child(icon_btn(
                            "img-ctb-last".into(),
                            "Jump to last",
                            &icons::D_ARROW_RIGHT,
                            tb.set_active_item(last),
                            cx,
                        ))
                        .child(icon_btn(
                            "img-ctb-zoom-out".into(),
                            "Zoom out",
                            &icons::ZOOM_OUT,
                            tb.action(ImageViewerAction::ZoomOut),
                            cx,
                        ))
                        .child(icon_btn(
                            "img-ctb-zoom-in".into(),
                            "Zoom in 2x instant",
                            &icons::ZOOM_IN,
                            tb.action_with(
                                ImageViewerAction::ZoomIn,
                                ImageViewerActionOptions::instant().with_zoom_rate(2.0),
                            ),
                            cx,
                        ))
                        .child(icon_btn(
                            "img-ctb-rot-180".into(),
                            "Rotate 180 instant",
                            &icons::REFRESH_RIGHT,
                            tb.action_with(
                                ImageViewerAction::Clockwise,
                                ImageViewerActionOptions::instant().with_rotate_deg(180.0),
                            ),
                            cx,
                        ))
                        .child(icon_btn(
                            "img-ctb-rot-ccw".into(),
                            "Rotate -90",
                            &icons::REFRESH_LEFT,
                            tb.action(ImageViewerAction::Anticlockwise),
                            cx,
                        ))
                        .child(icon_btn(
                            "img-ctb-reset".into(),
                            "Reset",
                            &icons::REFRESH,
                            tb.reset(),
                            cx,
                        ))
                        .child(icon_btn(
                            "img-ctb-dl".into(),
                            "Record download",
                            &icons::DOWNLOAD,
                            TxHandler::from_erased(move |_, tx| {
                                let name = format!("scene-{}.png", active + 1);
                                st_dl.set(
                                    STORE_SCOPE,
                                    KEY_DOWNLOAD_LOG,
                                    DownloadLogState {
                                        last_downloaded: Some(name),
                                    },
                                );
                                tx.instant();
                            }),
                            cx,
                        ))
                })
                .build(cx),
        )
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(6.0)
                .child(
                    text("Open preview to use custom toolbar: jump to last, 2× instant zoom, 180° instant rotate, reset, and offline download capture.")
                        .w_full()
                        .min_w(0.0)
                        .wrap()
                        .font(theme.font_sm())
                        .color(theme.text_color_regular),
                )
                .child(pill_badge(
                    &format!(
                        "Last download: {}",
                        dl.last_downloaded.as_deref().unwrap_or("none")
                    ),
                    theme.info.light_9,
                    theme.info.base,
                    Some(theme.info.light_5),
                    cx,
                )),
        )
}

fn build_viewer_placeholder(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let assets = ProceduralAssets::get_or_build(cx);
    let loading = cx
        .store()
        .get::<bool>(STORE_SCOPE, KEY_VIEWER_PH_LOADING)
        .unwrap_or(true);
    let handle = ImageHandle::new("img-vph-target");
    let list: Vec<ImageSource> = if loading {
        (0..SAMPLE_URLS.len()).map(|_| ImageSource::Loading).collect()
    } else {
        (0..SAMPLE_URLS.len())
            .map(|i| ImageSource::Pixels(assets.scene(i)))
            .collect()
    };

    let store_toggle = cx.store().clone();
    let store_open = cx.store().clone();
    let scope_open = cx.scope().to_owned();
    let hd_open = handle.clone();

    col()
        .w_full()
        .gap(12.0)
        .child(
            Image::new()
                .key("img-vph-target")
                .size(200.0, 150.0)
                .fit(ImageFit::Cover)
                .pixels(assets.scene(4))
                .preview_src_list(list)
                .show_progress(true)
                .hide_on_click_modal(true)
                .radius(theme.border_radius_base)
                .viewer_placeholder_slot(|active_index, _src, cx| {
                    col()
                        .gap(14.0)
                        .center()
                        .child(
                            ElIcon::new(&icons::LOADING)
                                .size(32.0)
                                .color(Color::WHITE)
                                .spin(true)
                                .build(cx),
                        )
                        .child(
                            text(format!("Loading image {}...", active_index + 1))
                                .font(cx.theme().font_base())
                                .color(Color::WHITE),
                        )
                })
                .build(cx),
        )
        .child(
            row()
                .flex_wrap()
                .gap(8.0)
                .child(
                    Button::new("Reload preview")
                        .key("img-vph-reload-btn")
                        .button_type(ButtonType::Primary)
                        .plain(true)
                        .on_press_any(move |tx| {
                            store_open.set(STORE_SCOPE, KEY_VIEWER_PH_LOADING, true);
                            hd_open.show_preview(&store_open, &scope_open, tx);
                        })
                        .build(cx),
                )
                .child(
                    Button::new(if loading {
                        "Simulate loaded"
                    } else {
                        "Simulate loading"
                    })
                    .key("img-vph-toggle-btn")
                    .on_press_any(move |tx| {
                        store_toggle.set(STORE_SCOPE, KEY_VIEWER_PH_LOADING, !loading);
                        tx.instant();
                    })
                    .build(cx),
                ),
        )
}

/// Pure-Rust deterministic procedural scenic artwork generator for offline gallery previews.
fn render_scenic_preview(scene: usize, width: u32, height: u32) -> Pixels {
    let mut buf = vec![0u8; (width * height * 4) as usize];
    let wf = width.max(1) as f32;
    let hf = height.max(1) as f32;

    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t.clamp(0.0, 1.0);
    let lerp_rgb = |c0: [f32; 3], c1: [f32; 3], t: f32| -> [f32; 3] {
        [
            lerp(c0[0], c1[0], t),
            lerp(c0[1], c1[1], t),
            lerp(c0[2], c1[2], t),
        ]
    };

    for y in 0..height {
        let v = y as f32 / hf;
        for x in 0..width {
            let u = x as f32 / wf;
            let rgb = match scene % 7 {
                0 => {
                    // Alpine peak at sunrise.
                    let sky = lerp_rgb([250.0, 175.0, 128.0], [72.0, 118.0, 196.0], (1.0 - v * 1.45).clamp(0.0, 1.0));
                    let sun_d = ((u - 0.72).powi(2) * 2.2 + (v - 0.28).powi(2)).sqrt();
                    let glow = (1.0 - sun_d * 3.2).clamp(0.0, 1.0).powi(2);
                    let mut c = lerp_rgb(sky, [255.0, 244.0, 214.0], glow);
                    let ridge1 = 0.56 - (u * 5.2).sin() * 0.09 - ((u - 0.35).abs() * 0.45).max(0.0) * 0.15;
                    let ridge2 = 0.66 - (u * 7.8 + 1.4).sin() * 0.06 - (u * 2.5).cos() * 0.04;
                    if v > 0.78 {
                        let refl = lerp_rgb([62.0, 96.0, 148.0], [220.0, 168.0, 142.0], ((v - 0.78) / 0.22) * 0.6);
                        let ripple = ((u * 40.0 + v * 90.0).sin() * 0.5 + 0.5) * 14.0;
                        c = [refl[0] + ripple, refl[1] + ripple * 0.8, refl[2] + ripple * 0.6];
                    } else if v > ridge2 {
                        c = lerp_rgb([42.0, 56.0, 88.0], [26.0, 34.0, 56.0], (v - ridge2) / 0.2);
                    } else if v > ridge1 {
                        let snow = ((ridge1 + 0.055 - v) / 0.055).clamp(0.0, 1.0);
                        let rock = lerp_rgb([92.0, 108.0, 148.0], [60.0, 74.0, 112.0], (v - ridge1) / 0.25);
                        c = lerp_rgb(rock, [242.0, 246.0, 255.0], snow * 0.9);
                    }
                    c
                }
                1 => {
                    // Emerald pine valley.
                    let sky = lerp_rgb([188.0, 232.0, 214.0], [74.0, 148.0, 168.0], (1.0 - v * 1.6).clamp(0.0, 1.0));
                    let mut c = sky;
                    let h1 = 0.48 + (u * 3.8 + 0.6).sin() * 0.07;
                    let h2 = 0.60 + (u * 6.0 + 2.1).sin() * 0.05;
                    let h3 = 0.73 + (u * 9.5 + 0.3).sin() * 0.035;
                    if v > h3 {
                        c = lerp_rgb([22.0, 78.0, 56.0], [12.0, 44.0, 34.0], (v - h3) / 0.3);
                    } else if v > h2 {
                        c = lerp_rgb([46.0, 122.0, 88.0], [28.0, 86.0, 62.0], (v - h2) / 0.25);
                    } else if v > h1 {
                        c = lerp_rgb([96.0, 168.0, 138.0], [62.0, 128.0, 102.0], (v - h1) / 0.25);
                    }
                    c
                }
                2 => {
                    // Turquoise ocean cove.
                    let mut c = lerp_rgb([214.0, 242.0, 255.0], [64.0, 158.0, 255.0], (1.0 - v * 2.0).clamp(0.0, 1.0));
                    if v > 0.48 {
                        let sea_t = ((v - 0.48) / 0.52).clamp(0.0, 1.0);
                        let wave = ((u * 26.0 + (v * 35.0).sin() * 1.6).sin() * 0.5 + 0.5) * 18.0;
                        c = lerp_rgb([28.0, 178.0, 198.0], [12.0, 76.0, 134.0], sea_t);
                        c = [c[0] + wave * 0.5, c[1] + wave * 0.9, c[2] + wave];
                        let sand_edge = 0.80 + (u * 4.5 + 1.0).sin() * 0.05;
                        if v > sand_edge {
                            c = lerp_rgb([240.0, 222.0, 184.0], [218.0, 188.0, 138.0], (v - sand_edge) / 0.2);
                        }
                    }
                    c
                }
                3 => {
                    // Golden desert dunes.
                    let sky = lerp_rgb([255.0, 224.0, 162.0], [218.0, 118.0, 76.0], (1.0 - v * 1.8).clamp(0.0, 1.0));
                    let sun_d = ((u - 0.30).powi(2) * 2.2 + (v - 0.32).powi(2)).sqrt();
                    let mut c = lerp_rgb(sky, [255.0, 250.0, 220.0], (1.0 - sun_d * 4.0).clamp(0.0, 1.0).powi(2));
                    let d1 = 0.54 + (u * 3.2 - 0.5).sin() * 0.08;
                    let d2 = 0.68 + (u * 4.6 + 1.8).sin() * 0.07;
                    if v > d2 {
                        c = lerp_rgb([188.0, 110.0, 56.0], [128.0, 68.0, 34.0], (v - d2) / 0.35);
                    } else if v > d1 {
                        c = lerp_rgb([234.0, 166.0, 92.0], [186.0, 114.0, 58.0], (v - d1) / 0.3);
                    }
                    c
                }
                4 => {
                    // Violet twilight aurora.
                    let mut c = lerp_rgb([22.0, 18.0, 58.0], [8.0, 14.0, 34.0], (1.0 - v * 1.3).clamp(0.0, 1.0));
                    let band1 = (-(v - (0.34 + (u * 5.0).sin() * 0.08)).powi(2) * 42.0).exp();
                    let band2 = (-(v - (0.44 + (u * 4.0 + 1.6).cos() * 0.06)).powi(2) * 58.0).exp();
                    c = [
                        c[0] + band1 * 56.0 + band2 * 148.0,
                        c[1] + band1 * 214.0 + band2 * 76.0,
                        c[2] + band1 * 184.0 + band2 * 226.0,
                    ];
                    let hill = 0.78 - (u * 6.5).sin() * 0.05;
                    if v > hill {
                        c = [10.0, 12.0, 22.0];
                    }
                    c
                }
                5 => {
                    // Sakura misty morning.
                    let mut c = lerp_rgb([255.0, 226.0, 236.0], [182.0, 198.0, 244.0], (1.0 - v * 1.5).clamp(0.0, 1.0));
                    let h1 = 0.56 + (u * 4.2 + 0.9).sin() * 0.06;
                    let h2 = 0.70 + (u * 6.8 + 2.5).sin() * 0.04;
                    if v > h2 {
                        c = lerp_rgb([230.0, 134.0, 166.0], [194.0, 96.0, 134.0], (v - h2) / 0.3);
                    } else if v > h1 {
                        c = lerp_rgb([246.0, 182.0, 206.0], [218.0, 142.0, 178.0], (v - h1) / 0.25);
                    }
                    c
                }
                _ => {
                    // Urban sunset skyline.
                    let mut c = lerp_rgb([255.0, 168.0, 128.0], [74.0, 62.0, 128.0], (1.0 - v * 1.35).clamp(0.0, 1.0));
                    let col_id = (u * 14.0).floor() as i32;
                    let b_hash = ((col_id.wrapping_mul(37) ^ 17).abs() % 100) as f32 / 100.0;
                    let roof = 0.42 + b_hash * 0.28;
                    if v > 0.78 {
                        c = lerp_rgb([42.0, 38.0, 68.0], [28.0, 24.0, 44.0], (v - 0.78) / 0.22);
                        let shimmer = ((u * 50.0).sin() * 0.5 + 0.5) * b_hash * 46.0;
                        c = [c[0] + shimmer, c[1] + shimmer * 0.55, c[2] + shimmer * 0.3];
                    } else if v > roof {
                        c = [24.0, 24.0, 42.0];
                        let wx = ((u * 14.0).fract() * 4.0) as i32;
                        let wy = ((v * 28.0).fract() * 2.0) as i32;
                        let lit = ((col_id * 13 + (v * 28.0) as i32 * 7 + wx * 3).abs() % 5) == 0;
                        if lit && wx > 0 && wx < 3 && wy == 0 {
                            c = [255.0, 214.0, 128.0];
                        }
                    }
                    c
                }
            };

            let off = ((y * width + x) * 4) as usize;
            buf[off] = rgb[0].clamp(0.0, 255.0) as u8;
            buf[off + 1] = rgb[1].clamp(0.0, 255.0) as u8;
            buf[off + 2] = rgb[2].clamp(0.0, 255.0) as u8;
            buf[off + 3] = 255;
        }
    }

    Pixels::from_rgba(width, height, buf)
}

const IMAGE_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "src / source / pixels", desc: "Offline-safe image source (`Empty`, `Url`, `Pixels`, `Loading`, `Error`)", ty: "ImageSource", default: "Empty" },
    ApiRow { name: "src_resolver", desc: "Optional URL -> `ImageLoadState` resolver (zero network fetch)", ty: "Fn(&str) -> ImageLoadState", default: "None" },
    ApiRow { name: "fit", desc: "How image fits container (`fill`, `contain`, `cover`, `none`, `scale-down`)", ty: "ImageFit", default: "Default" },
    ApiRow { name: "loading / lazy", desc: "Defer image reveal until scrolled into view", ty: "ImageLoading / bool", default: "Eager / false" },
    ApiRow { name: "preview_src_list", desc: "Sources shown in fullscreen `ImageViewer` on click", ty: "IntoIterator<Item = ImageSource>", default: "[]" },
    ApiRow { name: "initial_index", desc: "Initial preview index", ty: "usize", default: "0" },
    ApiRow { name: "zoom_rate", desc: "Zoom step multiplier", ty: "f32", default: "1.2" },
    ApiRow { name: "min_scale / max_scale", desc: "Zoom clamp bounds", ty: "f32 / f32", default: "0.2 / 7.0" },
    ApiRow { name: "hide_on_click_modal", desc: "Close viewer on backdrop click", ty: "bool", default: "false" },
    ApiRow { name: "close_on_press_escape", desc: "Close viewer on Escape key", ty: "bool", default: "true" },
    ApiRow { name: "show_progress", desc: "Show tabular `active / total` indicator", ty: "bool", default: "false" },
    ApiRow { name: "placeholder / error", desc: "Custom loading/error slots (error defaults to `cx.locale().image.error`)", ty: "Slot", default: "None" },
    ApiRow { name: "progress_slot / toolbar_slot", desc: "Custom viewer progress & toolbar renderers", ty: "Closure", default: "None" },
    ApiRow { name: "viewer_placeholder_slot / viewer_error_slot", desc: "Custom viewer loading & error overlays", ty: "Closure", default: "None" },
    ApiRow { name: "on_show / on_close / on_switch / on_rotate", desc: "Preview lifecycle callbacks", ty: "Typed / *_any", default: "[]" },
];

const IMAGE_VIEWER_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "open / default_open", desc: "Controlled or uncontrolled viewer visibility", ty: "Option<bool> / bool", default: "None / true" },
    ApiRow { name: "url_list / sources", desc: "List of preview image sources", ty: "Vec<ImageSource>", default: "[]" },
    ApiRow { name: "initial_index", desc: "Initial image index", ty: "usize", default: "0" },
    ApiRow { name: "infinite", desc: "Wrap prev/next navigation at boundaries", ty: "bool", default: "true" },
    ApiRow { name: "hide_on_click_modal", desc: "Allow backdrop click to close", ty: "bool", default: "false" },
    ApiRow { name: "close_on_press_escape", desc: "Allow Escape key to close", ty: "bool", default: "true" },
    ApiRow { name: "zoom_rate / scale", desc: "Zoom multiplier and initial clamped scale", ty: "f32 / f32", default: "1.2 / 1.0" },
    ApiRow { name: "min_scale / max_scale", desc: "Scale clamp range", ty: "f32 / f32", default: "0.2 / 7.0" },
    ApiRow { name: "show_progress", desc: "Show tabular `active / total` badge", ty: "bool", default: "false" },
    ApiRow { name: "focus_return", desc: "Key to restore keyboard focus on close", ty: "Option<String>", default: "None" },
];
