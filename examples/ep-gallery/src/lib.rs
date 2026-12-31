//! `ep-gallery`: Interactive 83-route Element Plus `2.14.10` documentation & component gallery
//! built on `element-plus-rune` and Rune native GPU rendering.

#![forbid(unsafe_code)]

pub mod chrome;
pub mod docs;
pub mod routes;
pub mod state;

use std::rc::Rc;

use element_plus_rune::prelude::*;
use rune::{AppSpec, Cx, El, ScrollSpec, col, row};

use state::{GalleryState, SCENES, init_state};

pub const APP_BRAND: &str = "Element Plus Rune";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_VERSION_TAG: &str = concat!("v", env!("CARGO_PKG_VERSION"));

/// Lists `(slug, demo_id, title)` for all interactive demos (`--list-demos`).
pub fn list_demos() -> Vec<(String, String, String)> {
    docs::collect_all_demos()
}

/// Renders the root `ep-gallery` UI tree (`0 FPS` idle when static).
pub fn view(s: &GalleryState, cx: &mut Cx<GalleryState>) -> El {
    let win_sz = cx.window_size();
    let page_w = (win_sz.0 - s.knobs_side_room()).max(320.0);
    let page_h = win_sz.1.max(240.0);
    let theme = s.theme().with_viewport_size(page_w, page_h);
    let is_mobile = theme.screens().is_mobile();
    configure_cx(cx, &theme);

    let ui_ctx = UiCtx::new(
        theme,
        s.locale.clone(),
        s.store.clone(),
        Rc::clone(&s.host),
    )
    .with_text_edit_pool(&s.text_edits, |st: &mut GalleryState| &mut st.text_edits)
    .with_window_key_opt(cx.window_key())
    .with_rune_shader_statuses(cx, builtin_shaders_slice());
    let ui = &ui_ctx;

    if s.isolate_demo.is_some() {
        let content = docs::render_route(s, ui);
        let root = ElApp::new(content).build(ui);
        return wrap_dev_knobs(root, s);
    }

    if is_mobile {
        chrome::push_mobile_drawer(s, ui);
    }

    let header = chrome::render_header(s, ui);
    let page_body = docs::render_route(s, ui);
    let pad_x = if is_mobile { 14.0 } else { 28.0 };
    let pad_y = if is_mobile { 16.0 } else { 24.0 };

    let content_scroll = col()
        .key("ep-gal-scroll")
        .w_full()
        .min_w(0.0)
        .grow(1.0)
        .min_h(0.0)
        .fill(ui.theme().bg_color_page)
        .px(pad_x)
        .py(pad_y)
        .scroll(ScrollSpec { stick_bottom: false })
        .child(
            col()
                .w_full()
                .min_w(0.0)
                .max_w(1180.0)
                .child(page_body),
        );

    let body = if is_mobile {
        content_scroll
    } else {
        row()
            .w_full()
            .min_w(0.0)
            .grow(1.0)
            .min_h(0.0)
            .child(chrome::render_sider(s, ui))
            .child(content_scroll)
    };

    let shell = col()
        .key("ep-gal-shell")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(ui.theme().bg_color_page)
        .child(header)
        .child(body);

    let root = ElApp::new(shell).build(ui);
    wrap_dev_knobs(root, s)
}

#[cfg(feature = "dev-knobs")]
fn wrap_dev_knobs(page: El, s: &GalleryState) -> El {
    let style = if s.dark {
        rune_knobs::Style::dark()
    } else {
        rune_knobs::Style::light()
    };
    rune_knobs::side(page, &s.knobs, state::KNOB_GROUPS, style, |st: &mut GalleryState| {
        &mut st.knobs
    })
}

#[cfg(not(feature = "dev-knobs"))]
fn wrap_dev_knobs(page: El, _s: &GalleryState) -> El {
    page
}

fn builtin_shaders_slice() -> &'static [rune::ShaderSpec] {
    static SPECS: std::sync::OnceLock<Vec<rune::ShaderSpec>> = std::sync::OnceLock::new();
    SPECS.get_or_init(element_plus_rune::builtin_shaders)
}

/// Builds the runnable `rune::App<GalleryState>` instance (`0 FPS` idle).
pub fn build_app() -> rune::App<GalleryState> {
    rune::text::set_language(Some("en-US"));
    let spec = AppSpec {
        scenes: SCENES,
        families: default_font_families(),
        poll: None,
        on_key: Some(|st, ev, tx| {
            #[cfg(feature = "dev-knobs")]
            if rune_knobs::key_groups(&mut st.knobs, state::KNOB_GROUPS, ev, tx) {
                return true;
            }
            let plain = !ev.mods.ctrl && !ev.mods.cmd && !ev.mods.alt && !ev.mods.shift;
            if plain && ev.key == rune::Key::Escape && st.mobile_nav_open {
                st.mobile_nav_open = false;
                return true;
            }
            if plain && st.isolate_demo.is_none() {
                let over_sider = st.last_window_pointer.is_some_and(|(x, _)| x < chrome::SIDER_WIDTH_LG);
                if !over_sider {
                    match ev.key {
                        rune::Key::PageDown => {
                            tx.scroll_page("ep-gal-scroll", 1);
                            return true;
                        }
                        rune::Key::PageUp => {
                            tx.scroll_page("ep-gal-scroll", -1);
                            return true;
                        }
                        _ => {}
                    }
                }
            }
            false
        }),
        ..AppSpec::new(
            concat!("Element Plus Rune v", env!("CARGO_PKG_VERSION")),
            (1280.0, 820.0),
            init_state,
            view,
        )
    };

    rune::App::new(spec)
        .on_window_event(|st, ev, _tx| {
            match ev {
                rune::WindowEvent::PointerMoved { x, y, .. } => {
                    st.last_window_pointer = Some((*x, *y));
                }
                rune::WindowEvent::PointerButton {
                    position: Some((x, y)),
                    ..
                } => {
                    st.last_window_pointer = Some((*x, *y));
                }
                _ => {}
            }
            false
        })
        .on_ime(|st, ime, tx| element_plus_rune::handle_ime(&st.store, ime, tx))
        .prewarm_shaders(element_plus_rune::builtin_shaders())
        .ambient_fps(165.0)
        .font_smoothing(default_font_smoothing())
        .script_fallback(*b"Hani", "Microsoft YaHei, PingFang SC, Noto Sans CJK SC")
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    if let Err(error) = build_app().try_run() {
        log_web_error(&format!("{error}"));
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn log_web_error(message: &str);
}
