//! Black-box contract test for `ep_primitives::dnd` (`@dnd-kit`-inspired module).
//!
//! Strictly depends ONLY on `ep_primitives`, `ep_tokens`, and `rune` — zero imports from
//! `ep_widgets` or `element_plus_rune` — proving arbitrary elements compose cleanly across vertical,
//! horizontal, click-vs-drag threshold, 2D grid, cross-container Kanban + Trash droppables,
//! portal `DragOverlay`, modifiers, `0.20s EASE_OUT` sibling slides, `Escape` flyback, and
//! `WidgetStore` frame-GC reclamation.

#![forbid(unsafe_code)]

use ep_primitives::dnd::{
    CollisionDetection, DndContext, DndData, DragModifier, DragOverlay, SortableDragStyle,
    SortingStrategy, array_move,
};
use ep_primitives::prelude::*;
use ep_primitives::testing::drivers::key_center;
use ep_primitives::testing::{RuneTestHarness, assertions};
use rune::{Color, Cursor, ElementInfo, Key, KeyEvent, Mods, col, el, row, text};

fn find_el<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> ElementInfo {
    h.runtime()
        .elements()
        .into_iter()
        .find(|e| !e.exiting && e.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing element `{key}`"))
}

fn has_live<S: 'static>(h: &RuneTestHarness<S>, key: &str) -> bool {
    h.runtime()
        .elements()
        .into_iter()
        .any(|e| !e.exiting && e.key.as_deref() == Some(key))
}

#[test]
fn vertical_handle_and_whole_item_sort_animation_escape_and_commit() {
    #[derive(Clone)]
    struct St {
        handle_items: Vec<String>,
        whole_items: Vec<String>,
    }

    let init = St {
        handle_items: vec!["A".into(), "B".into(), "C".into()],
        whole_items: vec!["W1".into(), "W2".into(), "W3".into()],
    };

    let mut h = RuneTestHarness::new(
        init,
        |s: &St, cx: &UiCtx| {
            let theme = cx.theme();
            let h_ids = s.handle_items.clone();
            let w_ids = s.whole_items.clone();

            let handle_list = DndContext::new("vert-handle")
                .collision_detection(CollisionDetection::ClosestCenterY)
                .modifier(DragModifier::RestrictToVerticalAxis)
                .on_drag_end(move |st: &mut St, ev, _| {
                    if let Some((from, to)) = ev.sortable_indices(&st.handle_items) {
                        array_move(&mut st.handle_items, from, to);
                    }
                })
                .build(cx, |dnd| {
                    let sortable = dnd
                        .sortable(h_ids)
                        .strategy(SortingStrategy::VerticalList)
                        .fallback_item_size(40.0);
                    col()
                        .key("vh-col")
                        .w(240.0)
                        .gap(8.0)
                        .children(s.handle_items.iter().map(|id| {
                            let item = sortable.item(id).drag_style(SortableDragStyle::Lift);
                            let grip = item.attach_handle(
                                el().key(format!("vh-grip-{id}"))
                                    .size(20.0, 20.0)
                                    .fill(theme.fill_color_light),
                            );
                            let body = row()
                                .key(format!("vh-item-{id}"))
                                .w_full()
                                .h(40.0)
                                .px(8.0)
                                .gap(8.0)
                                .center_y()
                                .fill(theme.bg_color)
                                .child(grip)
                                .child(item.wrap_content(text(id.clone()).font(theme.font_base())));
                            item.attach_node(body, theme)
                        }))
                });

            let whole_list = DndContext::new("vert-whole")
                .collision_detection(CollisionDetection::ClosestCenterY)
                .modifier(DragModifier::RestrictToVerticalAxis)
                .on_drag_end(move |st: &mut St, ev, _| {
                    if let Some((from, to)) = ev.sortable_indices(&st.whole_items) {
                        array_move(&mut st.whole_items, from, to);
                    }
                })
                .build(cx, |dnd| {
                    let sortable = dnd
                        .sortable(w_ids)
                        .strategy(SortingStrategy::VerticalList);
                    col()
                        .key("vw-col")
                        .w(240.0)
                        .gap(6.0)
                        .children(s.whole_items.iter().map(|id| {
                            let item = sortable.item(id).drag_style(SortableDragStyle::Lift);
                            let node = row()
                                .key(format!("vw-item-{id}"))
                                .w_full()
                                .h(38.0)
                                .px(8.0)
                                .center_y()
                                .fill(theme.bg_color)
                                .child(item.wrap_content(text(id.clone()).font(theme.font_base())));
                            item.attach_draggable_node(node, theme)
                        }))
                });

            row().padding(16.0).gap(24.0).child(handle_list).child(whole_list)
        },
        (600.0, 320.0),
    );
    h.settle_all();
    assertions::assert_no_duplicate_keys(h.runtime());

    // 1. Handle mode: pointer move mid-drag tracks 1:1, sibling B smoothly animates partway at frame 2,
    //    settles into vacated slot while held, then Escape cancels and flies back smoothly.
    let ay0 = find_el(&h, "vh-item-A").rect[1];
    let by0 = find_el(&h, "vh-item-B").rect[1];
    let (gx, gy) = key_center(h.runtime(), "vh-grip-A");
    h.runtime_mut().pointer_move(gx, gy);
    h.pump_frames(1, 1.0 / 60.0);
    h.runtime_mut().pointer_down(gx, gy);
    h.pump_frames(1, 1.0 / 60.0);
    h.runtime_mut().pointer_move(gx, gy + 48.0);
    h.pump_frames(2, 1.0 / 60.0);

    let a_mid = find_el(&h, "vh-item-A").rect[1];
    let b_mid = find_el(&h, "vh-item-B").rect[1];
    assert!(a_mid > ay0 + 40.0, "Dragged item A must follow pointer 1:1: {ay0} -> {a_mid}");
    assert!(
        b_mid < by0 - 2.0 && b_mid > ay0 + 2.0,
        "Sibling B must glide partway toward A's slot mid-drag: ay0={ay0}, by0={by0}, mid={b_mid}"
    );
    h.pump_until_idle(1.0 / 60.0, 30);
    assert!(
        (find_el(&h, "vh-item-B").rect[1] - ay0).abs() < 2.0,
        "Sibling B must settle at ay0 while held"
    );

    let esc = KeyEvent { key: Key::Escape, mods: Mods::default() };
    h.runtime_mut().key(esc.clone());
    let _ = h.runtime_mut().key_up(esc);
    h.pump_frames(1, 1.0 / 60.0);
    h.runtime_mut().pointer_up(gx, gy + 48.0);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert_eq!(h.state().handle_items, vec!["A", "B", "C"]);
    assert!((find_el(&h, "vh-item-A").rect[1] - ay0).abs() < 1.0);
    assert!((find_el(&h, "vh-item-B").rect[1] - by0).abs() < 1.0);

    // 2. Handle commit reorder (A -> slot C)
    h.drag_key("vh-grip-A", (0.0, 96.0), 8);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert_eq!(h.state().handle_items, vec!["B", "C", "A"]);

    // 3. Whole-item Escape rollback + commit reorder
    h.drag_and_cancel_with_escape("vw-item-W1", (0.0, 44.0), 6);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert_eq!(h.state().whole_items, vec!["W1", "W2", "W3"]);

    h.drag_key("vw-item-W1", (0.0, 44.0), 8);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert_eq!(h.state().whole_items, vec!["W2", "W1", "W3"]);
    assert!(!h.runtime().animating());
    assert!(h.runtime().next_wake().is_none());
}

#[test]
fn horizontal_activation_distance_preserves_click_and_reorders_on_drag() {
    #[derive(Clone)]
    struct St {
        items: Vec<String>,
        clicked: Option<String>,
        drag_starts: usize,
        drag_ends: usize,
    }

    let init = St {
        items: vec!["T1".into(), "T2".into(), "T3".into()],
        clicked: None,
        drag_starts: 0,
        drag_ends: 0,
    };

    let mut h = RuneTestHarness::new(
        init,
        |s: &St, cx: &UiCtx| {
            let theme = cx.theme();
            let ids = s.items.clone();
            DndContext::new("horiz-tabs")
                .activation_distance(8.0)
                .collision_detection(CollisionDetection::ClosestCenterX)
                .modifier(DragModifier::RestrictToHorizontalAxis)
                .on_drag_start(|st: &mut St, _, _| st.drag_starts += 1)
                .on_drag_end(|st: &mut St, ev, _| {
                    st.drag_ends += 1;
                    if let Some((from, to)) = ev.sortable_indices(&st.items) {
                        array_move(&mut st.items, from, to);
                    }
                })
                .build(cx, |dnd| {
                    let sortable = dnd
                        .sortable(ids)
                        .strategy(SortingStrategy::HorizontalList);
                    row()
                        .padding(16.0)
                        .gap(12.0)
                        .children(s.items.iter().map(|id| {
                            let id_click = id.clone();
                            let item = sortable
                                .item(id)
                                .drag_style(SortableDragStyle::TranslateOnly)
                                .cursor(Cursor::Move, Cursor::Move);
                            let pill = row()
                                .key(format!("pill-{id}"))
                                .w(90.0)
                                .h(32.0)
                                .center()
                                .fill(theme.bg_color)
                                .on_press(move |st: &mut St| st.clicked = Some(id_click.clone()))
                                .child(item.wrap_content(text(id.clone()).font(theme.font_base())));
                            item.attach_draggable_node(pill, theme)
                        }))
                })
        },
        (480.0, 140.0),
    );
    h.settle_all();

    // Small 4px pointer jitter (< 8.0 threshold) MUST trigger click and NOT start drag
    let (p2x, p2y) = key_center(h.runtime(), "pill-T2");
    h.runtime_mut().pointer_move(p2x, p2y);
    h.pump_frames(1, 1.0 / 60.0);
    h.runtime_mut().pointer_down(p2x, p2y);
    h.pump_frames(1, 1.0 / 60.0);
    h.runtime_mut().pointer_move(p2x + 4.0, p2y);
    h.pump_frames(1, 1.0 / 60.0);
    h.runtime_mut().pointer_up(p2x + 4.0, p2y);
    h.pump_frames(2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 15);
    assert_eq!(h.state().clicked.as_deref(), Some("T2"));
    assert_eq!(h.state().drag_starts, 0);
    assert_eq!(h.state().drag_ends, 0);
    assert_eq!(h.state().items, vec!["T1", "T2", "T3"]);

    // Full horizontal drag (>= 8.0 threshold) suppresses on_press and reorders T1 -> T3
    h.state_mut().clicked = None;
    h.drag_key("pill-T1", (204.0, 0.0), 10);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert_eq!(h.state().clicked, None, "Active drag must suppress on_press");
    assert_eq!(h.state().drag_starts, 1);
    assert_eq!(h.state().drag_ends, 1);
    assert_eq!(h.state().items, vec!["T2", "T3", "T1"]);
}

#[test]
fn rect_sorting_2d_grid_displacement_and_commit() {
    #[derive(Clone)]
    struct St {
        tiles: Vec<String>,
    }

    let init = St {
        tiles: (1..=6).map(|i| format!("G{i}")).collect(),
    };

    let mut h = RuneTestHarness::new(
        init,
        |s: &St, cx: &UiCtx| {
            let theme = cx.theme();
            let ids = s.tiles.clone();
            DndContext::new("grid-2d")
                .collision_detection(CollisionDetection::ClosestCenter)
                .on_drag_end(|st: &mut St, ev, _| {
                    if let Some((from, to)) = ev.sortable_indices(&st.tiles) {
                        array_move(&mut st.tiles, from, to);
                    }
                })
                .build(cx, |dnd| {
                    let sortable = dnd.sortable(ids).strategy(SortingStrategy::RectSorting);
                    // 3 columns x 2 rows using flex_wrap inside fixed container width
                    row()
                        .padding(16.0)
                        .w(360.0)
                        .gap(12.0)
                        .flex_wrap()
                        .children(s.tiles.iter().map(|id| {
                            let item = sortable
                                .item(id)
                                .drag_style(SortableDragStyle::Lift);
                            let card = row()
                                .key(format!("tile-{id}"))
                                .size(100.0, 64.0)
                                .center()
                                .fill(theme.bg_color)
                                .child(item.wrap_content(text(id.clone()).font(theme.font_base())));
                            item.attach_draggable_node(card, theme)
                        }))
                })
        },
        (420.0, 240.0),
    );
    h.settle_all();

    let g1_r0 = find_el(&h, "tile-G1").rect;
    let g2_r0 = find_el(&h, "tile-G2").rect;
    let g4_r0 = find_el(&h, "tile-G4").rect;
    assert!(g1_r0[0] < g2_r0[0] && g1_r0[1] < g4_r0[1], "Expected 2x3 grid layout");

    // Drag G1 diagonally onto G5's cell (row 2 col 2) and inspect mid-drag 2D reflow
    let (x0, y0) = key_center(h.runtime(), "tile-G1");
    let (x5, y5) = key_center(h.runtime(), "tile-G5");
    h.runtime_mut().pointer_move(x0, y0);
    h.pump_frames(1, 1.0 / 60.0);
    h.runtime_mut().pointer_down(x0, y0);
    h.pump_frames(1, 1.0 / 60.0);
    h.runtime_mut().pointer_move(x5, y5);
    h.pump_frames(2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 30);

    let g4_held = find_el(&h, "tile-G4").rect;
    assert!(
        g4_held[0] > g4_r0[0] + 50.0 && g4_held[1] < g4_r0[1] - 30.0,
        "G4 must reflow diagonally from row 2 col 1 into row 1 col 3: {g4_r0:?} -> {g4_held:?}"
    );
    h.runtime_mut().pointer_up(x5, y5);
    h.pump_frames(2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 30);
    assert_eq!(h.state().tiles, vec!["G2", "G3", "G4", "G5", "G1", "G6"]);
}

#[test]
fn cross_container_kanban_trash_droppable_portal_overlay_and_lifecycle() {
    #[derive(Clone)]
    struct St {
        todo: Vec<String>,
        done: Vec<String>,
        trashed: Vec<String>,
        log: Vec<String>,
    }

    let init = St {
        todo: vec!["K1".into(), "K2".into()],
        done: vec!["K3".into()],
        trashed: Vec::new(),
        log: Vec::new(),
    };

    let mut h = RuneTestHarness::new(
        init,
        |s: &St, cx: &UiCtx| {
            let theme = cx.theme();
            let todo_ids = s.todo.clone();
            let done_ids = s.done.clone();
            let todo_ids_end = todo_ids.clone();
            let done_ids_end = done_ids.clone();

            DndContext::new("kanban")
                .collision_detection(CollisionDetection::PointerWithin)
                .on_drag_start(|st: &mut St, ev, _| {
                    st.log.push(format!("Start:{}", ev.active.id));
                })
                .on_drag_over(|st: &mut St, ev, _| {
                    let oid = ev.over.as_ref().map_or("none", |o| o.id.as_str());
                    st.log.push(format!("Over:{}->{oid}", ev.active.id));
                })
                .on_drag_move(|st: &mut St, _, _| {
                    if !st.log.last().is_some_and(|l| l == "Move") {
                        st.log.push("Move".into());
                    }
                })
                .on_drag_cancel(|st: &mut St, ev, _| {
                    st.log.push(format!("Cancel:{}", ev.active.id));
                })
                .on_drag_end(move |st: &mut St, ev, _| {
                    let oid = ev.over.as_ref().map_or("none", |o| o.id.as_str());
                    st.log.push(format!("End:{}->{oid}", ev.active.id));
                    let Some(over) = &ev.over else {
                        return;
                    };
                    let src_col = ev.active.data.container_id.as_deref();
                    if over.id == "trash-zone" || over.data.tag.as_deref() == Some("trash") {
                        st.todo.retain(|x| x != &ev.active.id);
                        st.done.retain(|x| x != &ev.active.id);
                        st.trashed.push(ev.active.id.clone());
                        return;
                    }
                    let dst_col = over
                        .data
                        .container_id
                        .as_deref()
                        .or(Some(over.id.as_str()));
                    match (src_col, dst_col) {
                        (Some("col-todo"), Some("col-done")) => {
                            if let Some(pos) = todo_ids_end.iter().position(|x| x == &ev.active.id) {
                                let item = st.todo.remove(pos);
                                st.done.push(item);
                            }
                        }
                        (Some("col-done"), Some("col-todo")) => {
                            if let Some(pos) = done_ids_end.iter().position(|x| x == &ev.active.id) {
                                let item = st.done.remove(pos);
                                st.todo.push(item);
                            }
                        }
                        _ => {}
                    }
                })
                .build(cx, |dnd| {
                    let todo_sort = dnd
                        .sortable(todo_ids)
                        .container_id("col-todo")
                        .strategy(SortingStrategy::VerticalList);
                    let done_sort = dnd
                        .sortable(done_ids)
                        .container_id("col-done")
                        .strategy(SortingStrategy::VerticalList);

                    let col_todo_drop = dnd
                        .droppable("col-todo")
                        .data(DndData::container("col-todo"));
                    let col_done_drop = dnd
                        .droppable("col-done")
                        .data(DndData::container("col-done"));
                    let trash_drop = dnd
                        .droppable("trash-zone")
                        .data(DndData::new().with_tag("trash"));

                    let todo_el = col_todo_drop.attach(
                        col()
                            .key("col-todo")
                            .size(180.0, 200.0)
                            .padding(12.0)
                            .gap(8.0)
                            .fill(theme.fill_color_lighter)
                            .children(s.todo.iter().map(|id| {
                                let item = todo_sort
                                    .item(id)
                                    .drag_style(SortableDragStyle::OverlaySource { dim_opacity: 0.35 })
                                    .data(DndData::container("col-todo"));
                                item.attach_draggable_node(
                                    row()
                                        .key(format!("card-{id}"))
                                        .w_full()
                                        .h(36.0)
                                        .px(8.0)
                                        .center_y()
                                        .fill(theme.bg_color)
                                        .child(item.wrap_content(text(id.clone()))),
                                    theme,
                                )
                            })),
                    );

                    let done_fill = if col_done_drop.is_over() {
                        theme.primary.light_9
                    } else {
                        theme.fill_color_lighter
                    };
                    let done_el = col_done_drop.attach(
                        col()
                            .key("col-done")
                            .size(180.0, 200.0)
                            .padding(12.0)
                            .gap(8.0)
                            .fill(done_fill)
                            .children(s.done.iter().map(|id| {
                                let item = done_sort
                                    .item(id)
                                    .drag_style(SortableDragStyle::OverlaySource { dim_opacity: 0.35 })
                                    .data(DndData::container("col-done"));
                                item.attach_draggable_node(
                                    row()
                                        .key(format!("card-{id}"))
                                        .w_full()
                                        .h(36.0)
                                        .px(8.0)
                                        .center_y()
                                        .fill(theme.bg_color)
                                        .child(item.wrap_content(text(id.clone()))),
                                    theme,
                                )
                            })),
                    );

                    let trash_fill = if trash_drop.is_over() {
                        theme.danger.light_9
                    } else {
                        theme.fill_color
                    };
                    let trash_el = trash_drop.attach(
                        row()
                            .key("trash-zone")
                            .size(160.0, 64.0)
                            .center()
                            .fill(trash_fill)
                            .child(text("Trash").key("trash-lbl")),
                    );

                    DragOverlay::new(dnd)
                        .key("kanban-portal-overlay")
                        .push(cx, |active| {
                            row()
                                .w_full()
                                .h_full()
                                .px(8.0)
                                .center_y()
                                .fill(theme.bg_color_overlay)
                                .child(text(format!("Overlay: {}", active.id)))
                        });

                    row()
                        .padding(16.0)
                        .gap(16.0)
                        .child(todo_el)
                        .child(done_el)
                        .child(trash_el)
                })
        },
        (640.0, 280.0),
    );
    h.settle_all();

    // 1. Drag K1 + Escape -> verifies Start -> Over -> Move -> Cancel sequence & portal overlay mount/unmount
    let (kx, ky) = key_center(h.runtime(), "card-K1");
    let (tx, ty) = key_center(h.runtime(), "trash-zone");
    h.runtime_mut().pointer_move(kx, ky);
    h.pump_frames(1, 1.0 / 60.0);
    h.runtime_mut().pointer_down(kx, ky);
    h.pump_frames(1, 1.0 / 60.0);
    h.runtime_mut().pointer_move(tx, ty);
    h.pump_frames(2, 1.0 / 60.0);

    assert!(has_live(&h, "kanban-portal-overlay"), "Portal DragOverlay must mount while dragging");
    let overlay_el = find_el(&h, "kanban-portal-overlay");
    assert!(
        overlay_el.rect[0] > kx + 100.0,
        "Portal DragOverlay must follow cursor horizontally across containers"
    );
    assert!(find_el(&h, "card-K1").opacity <= 0.4, "OverlaySource must dim original slot");

    let esc = KeyEvent { key: Key::Escape, mods: Mods::default() };
    h.runtime_mut().key(esc.clone());
    let _ = h.runtime_mut().key_up(esc);
    h.pump_frames(1, 1.0 / 60.0);
    h.runtime_mut().pointer_up(tx, ty);
    h.pump_until_idle(1.0 / 60.0, 30);

    assert!(!has_live(&h, "kanban-portal-overlay"));
    assert_eq!(h.state().todo, vec!["K1", "K2"]);
    assert_eq!(h.state().log.first().map(String::as_str), Some("Start:K1"));
    assert_eq!(h.state().log.last().map(String::as_str), Some("Cancel:K1"));

    // 2. Cross-container drop K1 into empty bottom half of col-done
    h.state_mut().log.clear();
    let done_rect = find_el(&h, "col-done").rect;
    h.drag_key(
        "card-K1",
        (done_rect[0] + done_rect[2] * 0.5 - kx, done_rect[1] + 150.0 - ky),
        8,
    );
    h.pump_until_idle(1.0 / 60.0, 30);
    assert_eq!(h.state().todo, vec!["K2"]);
    assert_eq!(h.state().done, vec!["K3", "K1"]);
    assert!(h.state().log.iter().any(|s| s == "Over:K1->col-done"));
    assert_eq!(h.state().log.last().map(String::as_str), Some("End:K1->col-done"));

    // 3. Drag K3 from done to trash-zone
    h.drag_key(
        "card-K3",
        (tx - key_center(h.runtime(), "card-K3").0, ty - key_center(h.runtime(), "card-K3").1),
        8,
    );
    h.pump_until_idle(1.0 / 60.0, 30);
    assert_eq!(h.state().done, vec!["K1"]);
    assert_eq!(h.state().trashed, vec!["K3"]);
}

#[test]
fn modifiers_and_store_gc_clean_on_unmount() {
    #[derive(Clone)]
    struct St {
        mounted: bool,
        last_delta: [f32; 2],
    }

    let mut h = RuneTestHarness::new(
        St {
            mounted: true,
            last_delta: [0.0, 0.0],
        },
        |s: &St, cx: &UiCtx| {
            let theme = cx.theme();
            if !s.mounted {
                return col().key("unmounted").size(300.0, 300.0).fill(Color::TRANSPARENT);
            }
            col().child(
                DndContext::new("mod-ctx")
                    .modifier(DragModifier::SnapToGrid(20.0, 20.0))
                    .modifier(DragModifier::RestrictToContainer)
                    .modifier(DragModifier::Custom(std::rc::Rc::new(|args| {
                        [args.delta[0].min(120.0), args.delta[1]]
                    })))
                    .on_drag_end(|st: &mut St, ev, _| st.last_delta = ev.delta)
                    .build(cx, |dnd| {
                        let item = dnd.draggable("puck");
                        col()
                            .key("box-arena")
                            .size(200.0, 120.0)
                            .padding(10.0)
                            .fill(theme.fill_color_lighter)
                            .child(
                                item.attach_with_transform(
                                    el().key("puck").size(40.0, 40.0).fill(theme.primary.base),
                                    theme,
                                ),
                            )
                    }),
            )
        },
        (320.0, 240.0),
    );
    h.settle_all();

    let baseline = h.store().active_entry_count();
    assert!(baseline > 0, "Mounted DndContext must register one WidgetStore handle");

    // Drag (92, 130) -> snapped to (100, 140) -> clamped by [0..200, 0..120] container on [10..50, 10..50] -> max dy = 70 -> Custom caps dx=100 <= 120
    h.drag_key("puck", (92.0, 130.0), 6);
    h.pump_frames(2, 1.0 / 60.0);
    h.pump_until_idle(1.0 / 60.0, 20);
    assert_eq!(h.state().last_delta, [100.0, 70.0]);

    // Unmount DndContext -> pump > grace_epochs rendered frames -> 0 entries remain
    h.state_mut().mounted = false;
    h.pump_grace_epochs(1.0 / 60.0);
    h.assert_store_gc_clean(0);
    h.pump_until_idle(1.0 / 60.0, 120);
    h.assert_no_duplicate_keys();
    h.assert_no_sticky_mouse_focus();
    assert!(!h.runtime().animating());
    assert!(h.runtime().next_wake().is_none());
}
