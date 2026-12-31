//! Headless integration test suite sweeping all 83 `ep-gallery` routes via `RuneTestHarness`.
//!
//! Covers:
//! 1. Full-shell rendering of all 83 routes in `ALL_ROUTES` with zero duplicate keys, zero Rune
//!    key warnings, and zero sticky mouse focus.
//! 2. `0-FPS` idle settlement verification across all static routes (excluding routes that
//!    intentionally mount continuous spinners/flowing progress bars on initial load).
//! 3. `WidgetStore` Epoch GC verification across route navigation (both on `GalleryState::store`
//!    via full `ep_gallery::view` and on `RuneTestHarness::store()` via `render_route`).
//! 4. 8-way `run_matrix_with` (`Light/Dark × Standard/IdeDense × en-US/zh-CN`) verification across
//!    12 representative complex routes (core pages, Wave 5 pickers, and V2 virtualized routes).
//!
//! Note: `RuneTestHarness` (`crates/ep-primitives/src/testing/`) does not currently expose a
//! `RUNE_A11Y_WARN` / accessibility-warning inspection buffer, so a11y warnings are not asserted
//! programmatically here.

#![forbid(unsafe_code)]

use element_plus_rune::UiCtx;
use element_plus_rune::testing::{MatrixConfig, RuneTestHarness, run_matrix_with};
use ep_gallery::routes::{ALL_ROUTES, find_route};
use ep_gallery::state::{GalleryState, base_state};
use rune::{El, ScrollSpec, col};

const DESKTOP_VIEWPORT: (f32, f32) = (1280.0, 820.0);
const FRAME_DT: f64 = 1.0 / 60.0;
const IDLE_WINDOW_SECS: f64 = 0.35;

/// Routes that intentionally render continuously animated demos on initial load:
/// - `button`: `btn-load-default` / `btn-load-eleme` mount with `.loading(true)`
/// - `icon`: usage demo mounts `icons::LOADING` with `.spin(true)`
/// - `loading`: `basic_loading` and `custom_loading` default to `true`
/// - `progress`: striped demos mount with `.striped_flow(true)`
/// - `select`: `build_custom_loading` mounts `Select::loading(true)` (trigger CircularArc spinner)
/// - `select-v2`: `build_custom_loading` mounts `SelectV2::loading(true)` (trigger CircularArc spinner)
/// - `switch`: `sw-loading-on` / `sw-loading-off` mount with `.loading(true)`
/// - `table-v2`: `overlay` demo mounts `ElIcon::new(&icons::LOADING).spin(true)`
const CONTINUOUS_ANIMATION_ROUTES: &[&str] = &[
    "button",
    "icon",
    "loading",
    "progress",
    "select",
    "select-v2",
    "switch",
    "table-v2",
];

/// Stateful routes visited during `WidgetStore` Epoch GC verification.
const GC_ROUTE_SEQUENCE: &[&str] = &[
    "dialog",
    "image",
    "tooltip",
    "tour",
    "table",
    "tree",
    "select",
    "form",
    "cascader",
    "date-picker",
    "table-v2",
    "tree-v2",
];

/// Representative complex routes exercised under the full 8-way variant matrix.
const MATRIX_ROUTES: &[&str] = &[
    "overview",
    "button",
    "table",
    "tree",
    "form",
    "select",
    "color-picker",
    "date-picker",
    "datetime-picker",
    "select-v2",
    "table-v2",
    "tree-v2",
];

fn make_full_gallery_harness(route: &str) -> RuneTestHarness<GalleryState> {
    let mut state = base_state();
    state.open_route(route);
    let mut h = RuneTestHarness::with_cx(
        state,
        |s, cx, _ui| ep_gallery::view(s, cx),
        DESKTOP_VIEWPORT,
    );
    // `ep_gallery::view` already configures `Cx` and wraps its root in `ElApp::build`.
    h.set_wrap_el_app(false);
    h.set_configure_cx(false);
    h.enable_key_warnings();
    h.pump_rendered_frames(1, FRAME_DT);
    h.settle_all();
    h
}

fn render_route_body(s: &GalleryState, ui: &UiCtx) -> El {
    let theme = s
        .theme()
        .with_viewport_size(DESKTOP_VIEWPORT.0, DESKTOP_VIEWPORT.1);
    let derived_ui = ui
        .with_theme(theme)
        .with_locale(s.locale.clone())
        .with_text_edit_pool(&s.text_edits, |st: &mut GalleryState| &mut st.text_edits);
    let page_body = ep_gallery::docs::render_route(s, &derived_ui);
    col()
        .key("ep-route-sweep-scroll")
        .w_full()
        .h_full()
        .min_w(0.0)
        .min_h(0.0)
        .fill(derived_ui.theme().bg_color_page)
        .px(28.0)
        .py(24.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .child(
            col()
                .key("ep-route-sweep-inner")
                .w_full()
                .min_w(0.0)
                .max_w(1180.0)
                .child(page_body),
        )
}

fn pump_gallery_store_grace_epochs(h: &mut RuneTestHarness<GalleryState>) {
    let count = usize::try_from(h.state().store.grace_epochs().saturating_add(2))
        .expect("grace_epochs fits in usize");
    h.pump_rendered_frames(count, FRAME_DT);
}

#[test]
fn all_83_routes_render_with_zero_duplicate_keys_and_key_warnings() {
    assert_eq!(
        ALL_ROUTES.len(),
        83,
        "Expected official 83-route catalog (Overview + 82 docs pages)"
    );

    for route in ALL_ROUTES {
        let h = make_full_gallery_harness(route.slug);
        assert_eq!(
            h.state().active_route,
            route.slug,
            "Route `{}` failed to activate cleanly",
            route.slug
        );
        assert!(
            !h.elements().is_empty(),
            "Route `{}` rendered an empty element tree",
            route.slug
        );
        h.assert_no_duplicate_keys();
        h.assert_no_sticky_mouse_focus();
    }
}

#[test]
fn all_static_routes_settle_to_zero_fps_idle() {
    let mut checked = 0usize;
    for route in ALL_ROUTES {
        if CONTINUOUS_ANIMATION_ROUTES.contains(&route.slug) {
            continue;
        }
        let mut h = make_full_gallery_harness(route.slug);
        h.assert_motion_curve_and_zero_fps_idle("ep-gal-shell", FRAME_DT, IDLE_WINDOW_SECS);
        checked += 1;
    }

    let expected_static = ALL_ROUTES.len() - CONTINUOUS_ANIMATION_ROUTES.len();
    assert_eq!(
        checked, expected_static,
        "Expected all {expected_static} static routes to be checked for 0-FPS idle"
    );
}

#[test]
fn route_navigation_gcs_unmounted_widget_store_state() {
    let mut h = make_full_gallery_harness("overview");
    pump_gallery_store_grace_epochs(&mut h);
    let baseline = h.state().store.active_entry_count();
    let epoch_start = h.state().store.current_epoch();
    let mut peak_entries = baseline;

    for slug in GC_ROUTE_SEQUENCE {
        assert!(
            find_route(slug).is_some(),
            "GC route `{slug}` missing from ALL_ROUTES"
        );
        h.state_mut().open_route(slug);
        h.pump_rendered_frames(2, FRAME_DT);
        h.assert_no_duplicate_keys();
        peak_entries = peak_entries.max(h.state().store.active_entry_count());
    }

    assert!(
        peak_entries > baseline,
        "Expected stateful route navigation to allocate WidgetStore entries (baseline={baseline}, peak={peak_entries})"
    );
    assert!(
        h.state().store.current_epoch() > epoch_start,
        "Expected WidgetStore frame epoch to advance during navigation"
    );

    h.state_mut().open_route("overview");
    pump_gallery_store_grace_epochs(&mut h);

    let after_gc = h.state().store.active_entry_count();
    assert!(
        after_gc <= baseline,
        "Gallery WidgetStore GC leak after returning to overview: active_entry_count={after_gc} > baseline={baseline} (peak={peak_entries}, epoch={}, grace_epochs={})",
        h.state().store.current_epoch(),
        h.state().store.grace_epochs()
    );
    h.assert_no_duplicate_keys();
}

#[test]
fn render_route_via_harness_store_gc_clean() {
    let mut state = base_state();
    state.open_route("overview");
    let mut h = RuneTestHarness::new(state, render_route_body, DESKTOP_VIEWPORT);
    h.enable_key_warnings();
    h.pump_grace_epochs(FRAME_DT);

    let baseline = h.store().active_entry_count();
    let mut peak = baseline;

    for slug in ["dialog", "image", "tooltip", "tour"] {
        h.state_mut().open_route(slug);
        h.pump_rendered_frames(2, FRAME_DT);
        h.assert_no_duplicate_keys();
        peak = peak.max(h.store().active_entry_count());
    }

    assert!(
        peak > baseline,
        "Expected dialog/image/tooltip/tour routes to populate harness WidgetStore (baseline={baseline}, peak={peak})"
    );

    h.state_mut().open_route("overview");
    h.pump_grace_epochs(FRAME_DT);
    h.assert_store_gc_clean(baseline);
}

#[test]
fn representative_routes_pass_eight_way_matrix() {
    for slug in MATRIX_ROUTES {
        assert!(
            find_route(slug).is_some(),
            "Matrix route `{slug}` missing from ALL_ROUTES"
        );
        let route_slug = *slug;
        let report = run_matrix_with(
            MatrixConfig {
                viewport: DESKTOP_VIEWPORT,
                check_overflows: true,
            },
            |variant| {
                let mut s = base_state();
                s.dark = variant.dark;
                s.density = variant.density;
                // Set per-instance locale directly to avoid global `rune::text::set_language` races.
                s.locale = variant.to_locale();
                s.open_route(route_slug);
                s
            },
            render_route_body,
            |h, variant| {
                assert!(
                    !h.elements().is_empty(),
                    "[matrix:{route_slug}:{}] Rendered empty element tree",
                    variant.id()
                );
                assert_eq!(
                    h.locale().lang_tag(),
                    variant.locale.tag(),
                    "[matrix:{route_slug}:{}] Locale mismatch",
                    variant.id()
                );
                h.assert_no_duplicate_keys();
                h.assert_no_sticky_mouse_focus();
            },
        );
        assert_eq!(
            report.variants.len(),
            8,
            "Expected all 8 matrix variants to complete for `{route_slug}`"
        );
    }
}
