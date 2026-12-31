#![forbid(unsafe_code)]

//! Quantitative performance, memory RSS, `WidgetStore` GC, and `0-FPS` idle benchmark suite
//! for **Element Plus Rune (`v0.1.1`)**.
//!
//! Run explicitly (all benchmarks are `#[ignore]` in default test sweeps):
//! `cargo test --profile test-quick -p ep-gallery --test perf_bench -- --ignored --nocapture --test-threads=1`

use std::process::Command;
use std::rc::Rc;
use std::time::{Duration, Instant};

use element_plus_rune::data::{TableV2, TableV2Column, TreeV2, TreeV2Node};
use element_plus_rune::form::{SelectV2, SelectV2Option};
use element_plus_rune::testing::RuneTestHarness;
use ep_gallery::routes::ALL_ROUTES;
use ep_gallery::state::{GalleryState, base_state};
use rune::{Env, Runtime, WheelEvent, col};

const DESKTOP_VIEWPORT: (f32, f32) = (1280.0, 820.0);
const FRAME_DT: f64 = 1.0 / 60.0;

/// Routes that intentionally render continuously animated demos on initial load
/// (matches `examples/ep-gallery/tests/route_sweep.rs`).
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

#[derive(Clone, Copy, Debug)]
struct Stats {
    p50: f64,
    p95: f64,
    p99: f64,
    max: f64,
    mean: f64,
    max_step_jitter: f64,
}

fn compute_stats(samples_ms: &[f64]) -> Stats {
    assert!(!samples_ms.is_empty());
    let mut sorted = samples_ms.to_vec();
    sorted.sort_by(f64::total_cmp);
    let pick = |p: f64| -> f64 {
        let idx = ((sorted.len() - 1) as f64 * p).round() as usize;
        sorted[idx.min(sorted.len() - 1)]
    };
    let mean = samples_ms.iter().sum::<f64>() / samples_ms.len() as f64;
    let max_step_jitter = samples_ms
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0_f64, f64::max);
    Stats {
        p50: pick(0.50),
        p95: pick(0.95),
        p99: pick(0.99),
        max: sorted[sorted.len() - 1],
        mean,
        max_step_jitter,
    }
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

fn print_stats(label: &str, stats: Stats) {
    let flag = if stats.p95 > 16.6 { "  [>16.6ms]" } else { "" };
    println!(
        "{label:<40} | P50={:7.3} ms | P95={:7.3} ms | P99={:7.3} ms | Max={:7.3} ms | Jitter={:7.3} ms | Mean={:7.3} ms{flag}",
        stats.p50, stats.p95, stats.p99, stats.max, stats.max_step_jitter, stats.mean
    );
}

#[cfg(target_os = "windows")]
fn sample_process_memory_mib() -> (f64, f64) {
    let pid = std::process::id();
    let script = format!("$p=Get-Process -Id {pid}; \"$($p.WorkingSet64),$($p.PrivateMemorySize64)\"");
    let out = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .output();
    if let Ok(output) = out
        && output.status.success()
    {
        let txt = String::from_utf8_lossy(&output.stdout);
        let mut parts = txt.trim().split(',');
        if let (Some(ws), Some(priv_b)) = (parts.next(), parts.next())
            && let (Ok(ws_v), Ok(pr_v)) = (ws.trim().parse::<f64>(), priv_b.trim().parse::<f64>())
        {
            let mib = 1024.0 * 1024.0;
            return (ws_v / mib, pr_v / mib);
        }
    }
    (0.0, 0.0)
}

#[cfg(not(target_os = "windows"))]
fn sample_process_memory_mib() -> (f64, f64) {
    (0.0, 0.0)
}

fn make_gallery_rt(route: &str) -> Runtime<GalleryState> {
    let mut s = base_state();
    s.open_route(route);
    let mut rt = Runtime::new(s, ep_gallery::view, DESKTOP_VIEWPORT, Env::default());
    let _ = rt.frame(FRAME_DT);
    rt
}

fn settle_idle(rt: &mut Runtime<GalleryState>) -> bool {
    for _ in 0..4 {
        let _ = rt.frame(FRAME_DT);
    }
    let mut hops = 0u32;
    for _ in 0..240 {
        if !rt.animating() {
            if let Some(w) = rt.next_wake()
                && hops < 4
                && w.as_secs_f64() <= 3.5
            {
                hops += 1;
                let _ = rt.frame(w.as_secs_f64() + 0.01);
                continue;
            }
            break;
        }
        let _ = rt.frame(FRAME_DT);
    }
    let mut quiet = 0usize;
    for _ in 0..3 {
        let _ = rt.frame(FRAME_DT);
        if !rt.animating() && rt.next_wake().is_none() {
            quiet += 1;
        }
    }
    quiet == 3
}

fn wheel_down(x: f32, y: f32, dy: f32) -> WheelEvent {
    WheelEvent::new(0.0, dy)
        .ticks(Some(dy / 120.0))
        .at(x, y)
}

fn pump_gallery_gc(rt: &mut Runtime<GalleryState>) {
    let n = usize::try_from(rt.state.store.grace_epochs().saturating_add(2)).unwrap_or(6);
    for _ in 0..n {
        rt.invalidate();
        let _ = rt.frame(FRAME_DT);
    }
}

#[derive(Clone)]
struct BenchRow {
    id: String,
    cells: [String; 6],
}

#[test]
#[ignore]
fn bench_01_all_83_routes_cold_and_hot() {
    assert_eq!(ALL_ROUTES.len(), 83);
    let mut rt = make_gallery_rt("overview");
    let _ = rt.frame(FRAME_DT);

    let mut cold_ms = Vec::with_capacity(ALL_ROUTES.len());
    let mut cold_named = Vec::with_capacity(ALL_ROUTES.len());
    for route in ALL_ROUTES {
        rt.state.open_route(route.slug);
        rt.invalidate();
        let t0 = Instant::now();
        let _ = rt.frame(FRAME_DT);
        let dt = ms(t0.elapsed());
        cold_ms.push(dt);
        cold_named.push((route.slug, dt));
    }

    let mut hot_ms = Vec::with_capacity(ALL_ROUTES.len());
    let mut hot_named = Vec::with_capacity(ALL_ROUTES.len());
    for route in ALL_ROUTES {
        rt.state.open_route(route.slug);
        rt.invalidate();
        let t0 = Instant::now();
        let _ = rt.frame(FRAME_DT);
        let dt = ms(t0.elapsed());
        hot_ms.push(dt);
        hot_named.push((route.slug, dt));
    }

    println!("\n=== BENCH 01: ALL 83 ROUTES (1280x820) ===");
    print_stats("83 routes cold mount", compute_stats(&cold_ms));
    print_stats("83 routes hot revisit", compute_stats(&hot_ms));

    cold_named.sort_by(|a, b| b.1.total_cmp(&a.1));
    hot_named.sort_by(|a, b| b.1.total_cmp(&a.1));
    println!("Top-5 slowest cold:");
    for (slug, dt) in cold_named.iter().take(5) {
        println!("  {slug:<24} {dt:7.3} ms");
    }
    println!("Top-5 slowest hot:");
    for (slug, dt) in hot_named.iter().take(5) {
        println!("  {slug:<24} {dt:7.3} ms");
    }
}

#[test]
#[ignore]
fn bench_02_table_v2_100k_rows_scroll() {
    struct St {
        rows: Rc<Vec<BenchRow>>,
    }
    let rows: Vec<BenchRow> = (0..100_000)
        .map(|r| BenchRow {
            id: format!("row-{r}"),
            cells: [
                format!("Item #{r:06}"),
                format!("Category {}", r % 12),
                format!("{:.2}", (r as f64) * 1.37),
                format!("{}%", r % 100),
                if r % 3 == 0 {
                    "Active".to_owned()
                } else {
                    "Pending".to_owned()
                },
                format!("2026-12-{:02}", (r % 28) + 1),
            ],
        })
        .collect();

    let mut h = RuneTestHarness::new(
        St {
            rows: Rc::new(rows),
        },
        |s, cx| {
            let cols: Vec<TableV2Column<BenchRow>> = (0..6)
                .map(|c| {
                    TableV2Column::new(format!("col-{c}"), format!("Column {c}"))
                        .width(180.0)
                        .value(move |r: &BenchRow| r.cells[c].clone())
                })
                .collect();
            let tbl = TableV2::new(Rc::clone(&s.rows))
                .key("bench-tv2-100k")
                .width(1080.0)
                .height(480.0)
                .fixed(true)
                .row_key(|r, _| r.id.clone())
                .columns(cols)
                .build(cx);
            col().w_full().h_full().child(tbl)
        },
        (1120.0, 520.0),
    );
    let t_mount = Instant::now();
    h.pump_rendered_frames(1, FRAME_DT);
    let mount_ms = ms(t_mount.elapsed());
    let rendered_els = h.elements().len();

    let mut samples = Vec::with_capacity(60);
    for step in 0..60 {
        let dy = if step % 2 == 0 { -240.0 } else { -180.0 };
        let t0 = Instant::now();
        h.runtime_mut().wheel_event(wheel_down(400.0, 260.0, dy));
        h.pump_rendered_frames(1, FRAME_DT);
        samples.push(ms(t0.elapsed()));
    }

    let (ws, priv_mb) = sample_process_memory_mib();
    println!("\n=== BENCH 02: TableV2 100,000 ROWS x 6 COLS ===");
    println!("First mount: {mount_ms:7.3} ms | Live Rune elements: {rendered_els} (O(visible))");
    print_stats("TableV2 100k scroll (60f)", compute_stats(&samples));
    println!("Process memory (isolated): WS={ws:.2} MiB | Private={priv_mb:.2} MiB");
    assert!(rendered_els < 500, "expected O(visible) elements, got {rendered_els}");
}

#[test]
#[ignore]
fn bench_03_select_v2_10k_options_scroll() {
    struct St {
        options: Rc<Vec<SelectV2Option>>,
    }
    let options: Vec<SelectV2Option> = (0..10_000)
        .map(|i| SelectV2Option::new(format!("opt-{i}"), format!("Option #{i:05} — Element Plus")))
        .collect();

    let mut h = RuneTestHarness::new(
        St {
            options: Rc::new(options),
        },
        |s, cx| {
            let sel = SelectV2::new("bench-sv2-10k")
                .width(300.0)
                .open(true)
                .scrollbar_always_on(true)
                .options_shared(Rc::clone(&s.options))
                .build(cx);
            col().w_full().h_full().px(20.0).py(20.0).child(sel)
        },
        (600.0, 520.0),
    );
    let t_mount = Instant::now();
    h.pump_rendered_frames(2, FRAME_DT);
    let mount_ms = ms(t_mount.elapsed());
    let rendered_els = h.elements().len();

    let mut samples = Vec::with_capacity(60);
    for _ in 0..60 {
        let t0 = Instant::now();
        h.runtime_mut().wheel_event(wheel_down(150.0, 200.0, -180.0));
        h.pump_rendered_frames(1, FRAME_DT);
        samples.push(ms(t0.elapsed()));
    }

    let (ws, priv_mb) = sample_process_memory_mib();
    println!("\n=== BENCH 03: SelectV2 10,000 OPTIONS (OPEN) ===");
    println!("Open mount: {mount_ms:7.3} ms | Live Rune elements: {rendered_els} (O(visible))");
    print_stats("SelectV2 10k scroll (60f)", compute_stats(&samples));
    println!("Process memory (isolated): WS={ws:.2} MiB | Private={priv_mb:.2} MiB");
    assert!(rendered_els < 400, "expected O(visible) elements, got {rendered_els}");
}

#[test]
#[ignore]
fn bench_04_tree_v2_10k_nodes_scroll() {
    struct St {
        nodes: Rc<Vec<TreeV2Node>>,
    }
    // 100 roots x 10 children x 10 leaves = 11,100 total nodes; expand first 20 roots (~2,200 visible).
    let nodes: Vec<TreeV2Node> = (0..100)
        .map(|r| {
            let ch: Vec<TreeV2Node> = (0..10)
                .map(|c| {
                    let leaves: Vec<TreeV2Node> = (0..10)
                        .map(|l| TreeV2Node::leaf(format!("n-{r}-{c}-{l}"), format!("Leaf {r}-{c}-{l}")))
                        .collect();
                    TreeV2Node::new(format!("n-{r}-{c}"), format!("Branch {r}-{c}")).children(leaves)
                })
                .collect();
            TreeV2Node::new(format!("n-{r}"), format!("Root {r}")).children(ch)
        })
        .collect();
    let expanded: Vec<String> = (0..20)
        .flat_map(|r| {
            std::iter::once(format!("n-{r}"))
                .chain((0..10).map(move |c| format!("n-{r}-{c}")))
        })
        .collect();

    let mut h = RuneTestHarness::new(
        St {
            nodes: Rc::new(nodes),
        },
        move |s, cx| {
            let tree = TreeV2::new("bench-tree-v2-10k", Rc::clone(&s.nodes))
                .max_width(600.0)
                .height(320.0)
                .default_expanded_keys(expanded.clone())
                .build(cx);
            col().w_full().h_full().px(16.0).py(16.0).child(tree)
        },
        (720.0, 420.0),
    );
    let t_mount = Instant::now();
    h.pump_rendered_frames(1, FRAME_DT);
    let mount_ms = ms(t_mount.elapsed());
    let rendered_els = h.elements().len();

    let mut samples = Vec::with_capacity(60);
    for _ in 0..60 {
        let t0 = Instant::now();
        h.runtime_mut().wheel_event(wheel_down(250.0, 180.0, -160.0));
        h.pump_rendered_frames(1, FRAME_DT);
        samples.push(ms(t0.elapsed()));
    }

    let (ws, priv_mb) = sample_process_memory_mib();
    println!("\n=== BENCH 04: TreeV2 11,100 NODES (2,200+ EXPANDED) ===");
    println!("First mount: {mount_ms:7.3} ms | Live Rune elements: {rendered_els} (O(visible))");
    print_stats("TreeV2 11.1k scroll (60f)", compute_stats(&samples));
    println!("Process memory (isolated): WS={ws:.2} MiB | Private={priv_mb:.2} MiB");
    assert!(rendered_els < 400, "expected O(visible) elements, got {rendered_els}");
}

#[test]
#[ignore]
fn bench_05_core_routes_theme_and_resize_frames() {
    println!("\n=== BENCH 05: CORE INTERACTIVE ROUTES (DARK / DENSITY / LOCALE TOGGLE) ===");
    for slug in ["form", "table", "date-picker", "color-picker-panel", "slider", "tabs"] {
        let mut rt = make_gallery_rt(slug);
        let _ = settle_idle(&mut rt);
        let mut samples = Vec::with_capacity(24);
        for i in 0..24 {
            match i % 3 {
                0 => rt.state.toggle_dark(),
                1 => rt.state.cycle_density(),
                _ => rt.state.toggle_locale(),
            }
            rt.invalidate();
            let t0 = Instant::now();
            let _ = rt.frame(FRAME_DT);
            samples.push(ms(t0.elapsed()));
        }
        print_stats(&format!("{slug} toggle (24f)"), compute_stats(&samples));
    }
}

#[test]
#[ignore]
fn bench_06_memory_store_gc_and_zero_fps_idle() {
    let mut rt = make_gallery_rt("overview");
    pump_gallery_gc(&mut rt);
    let baseline_store = rt.state.store.active_entry_count();
    let (ws0, pr0) = sample_process_memory_mib();

    println!("\n=== BENCH 06: MEMORY RSS, WidgetStore GC & 0-FPS IDLE (83x3 + 20 TOGGLES) ===");
    println!("Baseline (overview)   | WS={ws0:7.2} MiB | Private={pr0:7.2} MiB | Store={baseline_store}");

    let mut non_idle = Vec::new();
    let mut peak_store = baseline_store;
    let mut round_ws = Vec::new();

    for round in 1..=3 {
        let mut deltas: Vec<(&'static str, f64)> = Vec::new();
        for route in ALL_ROUTES {
            let (_, pr_before) = if round == 1 { sample_process_memory_mib() } else { (0.0, 0.0) };
            rt.state.open_route(route.slug);
            rt.invalidate();
            let _ = rt.frame(FRAME_DT);
            let _ = rt.frame(FRAME_DT);
            peak_store = peak_store.max(rt.state.store.active_entry_count());
            if round == 1 {
                let (_, pr_after) = sample_process_memory_mib();
                let d = pr_after - pr_before;
                if d > 0.5 {
                    deltas.push((route.slug, d));
                }
                if !CONTINUOUS_ANIMATION_ROUTES.contains(&route.slug) && !settle_idle(&mut rt) {
                    non_idle.push(route.slug);
                }
            }
        }
        if round == 1 && !deltas.is_empty() {
            deltas.sort_by(|a, b| b.1.total_cmp(&a.1));
            let top: Vec<String> = deltas
                .iter()
                .take(5)
                .map(|(s, d)| format!("{s}(+{d:.1}MiB)"))
                .collect();
            println!("Round 1 top Private deltas: {}", top.join(", "));
        }
        rt.state.open_route("overview");
        pump_gallery_gc(&mut rt);
        let (ws, pr) = sample_process_memory_mib();
        round_ws.push((ws, pr));
        println!(
            "After Round {round} (83x{round})  | WS={ws:7.2} MiB | Private={pr:7.2} MiB | Store={} (peak {peak_store}) | TextPool={}",
            rt.state.store.active_entry_count(),
            rt.state.text_edits.len()
        );
    }

    for i in 0..20 {
        match i % 3 {
            0 => rt.state.toggle_dark(),
            1 => rt.state.cycle_density(),
            _ => rt.state.toggle_locale(),
        }
        rt.invalidate();
        let _ = rt.frame(FRAME_DT);
    }
    rt.state.set_locale_tag("en-US");
    rt.state.dark = false;
    rt.state.density = element_plus_rune::theme::DensityProfile::Standard;
    rt.state.open_route("overview");
    pump_gallery_gc(&mut rt);
    let (ws_end, pr_end) = sample_process_memory_mib();
    let store_end = rt.state.store.active_entry_count();
    println!(
        "After 20 toggles      | WS={ws_end:7.2} MiB | Private={pr_end:7.2} MiB | Store={store_end} (peak {peak_store})"
    );
    let (ws1, pr1) = round_ws[0];
    let (ws3, pr3) = round_ws[2];
    println!(
        "Delta R1 -> R3        | WS={:+.2} MiB | Private={:+.2} MiB | Store end={store_end} (baseline={baseline_store})",
        ws3 - ws1,
        pr3 - pr1
    );
    println!("Non-idle static pages ({}): {:?}", non_idle.len(), non_idle);

    assert!(non_idle.is_empty(), "non-idle static pages: {non_idle:?}");
    assert!(
        store_end <= baseline_store,
        "WidgetStore GC leak: end={store_end} > baseline={baseline_store}"
    );
}
