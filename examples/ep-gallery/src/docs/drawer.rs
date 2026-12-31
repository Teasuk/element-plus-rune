//! Interactive Element Plus `2.14.10` `Drawer` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/drawer/{basic-usage,no-title,nested-drawer,customization-header,customization-content,modal,resizable}.vue`.

use element_plus_rune::basic::button::Button;
use element_plus_rune::feedback::drawer::{Drawer, DrawerPlacement};
use element_plus_rune::form::radio::{Radio, RadioButton, RadioGroup};
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{El, TxHandler, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const DRAWER_DOC_SCOPE: &str = "ep-doc-drawer";
const DRAWER_DOC_KEY: &str = "state";

#[derive(Clone, Debug, PartialEq, Eq)]
struct DrawerDocState {
    direction: DrawerPlacement,
    basic_open: bool,
    footer_open: bool,
    footer_choice: usize,
    no_title_open: bool,
    nested_outer_open: bool,
    nested_inner_open: bool,
    custom_header_open: bool,
    table_open: bool,
    form_open: bool,
    form_loading: bool,
    modal_open: bool,
    modal_bg_clicks: usize,
    resizable_direction: DrawerPlacement,
    resizable_open: bool,
    last_event: String,
}

impl Default for DrawerDocState {
    fn default() -> Self {
        Self {
            direction: DrawerPlacement::Right,
            basic_open: false,
            footer_open: false,
            footer_choice: 0,
            no_title_open: false,
            nested_outer_open: false,
            nested_inner_open: false,
            custom_header_open: false,
            table_open: false,
            form_open: false,
            form_loading: false,
            modal_open: false,
            modal_bg_clicks: 0,
            resizable_direction: DrawerPlacement::Right,
            resizable_open: false,
            last_event: String::from("None"),
        }
    }
}

fn read_state(cx: &UiCtx) -> DrawerDocState {
    cx.store()
        .get_or_insert_with(DRAWER_DOC_SCOPE, DRAWER_DOC_KEY, DrawerDocState::default)
}

fn mutate(cx: &UiCtx, f: impl Fn(&mut DrawerDocState) + 'static) -> TxHandler {
    let store = cx.store().clone();
    TxHandler::any(move |_| {
        store.update(
            DRAWER_DOC_SCOPE,
            DRAWER_DOC_KEY,
            DrawerDocState::default,
            |st| f(st),
        );
    })
}

const DIRECTIONS: [(DrawerPlacement, &str, &str); 4] = [
    (DrawerPlacement::Left, "left to right", "ltr"),
    (DrawerPlacement::Right, "right to left", "rtl"),
    (DrawerPlacement::Top, "top to bottom", "ttb"),
    (DrawerPlacement::Bottom, "bottom to top", "btt"),
];

fn placement_as_str(dir: DrawerPlacement) -> &'static str {
    match dir {
        DrawerPlacement::Left => "ltr",
        DrawerPlacement::Right => "rtl",
        DrawerPlacement::Top => "ttb",
        DrawerPlacement::Bottom => "btt",
    }
}

fn placement_from_str(s: &str) -> DrawerPlacement {
    match s {
        "ltr" => DrawerPlacement::Left,
        "ttb" => DrawerPlacement::Top,
        "btt" => DrawerPlacement::Bottom,
        _ => DrawerPlacement::Right,
    }
}

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let theme = cx.theme();
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let ds = read_state(cx);

    let subtitle = if is_zh {
        "屏幕边缘滑出的浮层面板，完整对齐 Element Plus 2.14.10 的四方向滑出、无标题、多层嵌套、自定义头部/内容、穿透非模态与可拖拽调整尺寸。"
    } else {
        "Edge-sliding overlay panel matching Element Plus 2.14.10 with 4 directions, headerless mode, nested stacking, custom header/content slots, penetrable non-modal mode, and resizable edge dragging."
    };

    let status_bar = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .child(pill_badge(
            &format!(
                "{}: {}",
                if is_zh { "最近事件" } else { "Last event" },
                ds.last_event
            ),
            theme.primary.light_9,
            theme.primary.base,
            Some(theme.primary.light_5),
            cx,
        ));

    col()
        .key("ep-doc-drawer")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(status_bar)
        .child(demo_card(
            "drawer-demo-basic-usage",
            if is_zh {
                "基础用法 (basic-usage)"
            } else {
                "Basic usage"
            },
            "Choose one of four directions (`ltr`/`rtl`/`ttb`/`btt`) and open a basic Drawer or a Drawer with header and footer slots.",
            build_basic_usage(&ds, cx),
            cx,
        ))
        .child(demo_card(
            "drawer-demo-no-title",
            if is_zh {
                "不添加 Title (no-title)"
            } else {
                "No Title"
            },
            "Set `with_header(false)` to reclaim vertical space when a title bar and close icon are not needed.",
            build_no_title(&ds, cx),
            cx,
        ))
        .child(demo_card(
            "drawer-demo-nested-drawer",
            if is_zh {
                "多层嵌套 (nested-drawer)"
            } else {
                "Nested Drawer"
            },
            "Stack multiple Drawers cleanly via `cx.push_modal(...)` — dismissing the inner Drawer leaves the outer Drawer open.",
            build_nested_drawer(&ds, cx),
            cx,
        ))
        .child(demo_card(
            "drawer-demo-customization-header",
            if is_zh {
                "自定义头部 (customization-header)"
            } else {
                "Customized Header"
            },
            "Hide the default close button (`show_close(false)`) and use `.header_with(...)` receiving the close `TxHandler`.",
            build_customization_header(&ds, cx),
            cx,
        ))
        .child(demo_card(
            "drawer-demo-customization-content",
            if is_zh {
                "自定义内容 (customization-content)"
            } else {
                "Customized Content"
            },
            "Embed rich scrollable content such as a structured data table or a form with submit/loading state.",
            build_customization_content(&ds, cx),
            cx,
        ))
        .child(demo_card(
            "drawer-demo-modal",
            if is_zh {
                "穿透非模态 (modal)"
            } else {
                "Modal Penetrable"
            },
            "Combine `modal(false)` and `modal_penetrable(true)` so the page behind the Drawer stays clickable.",
            build_modal(&ds, cx),
            cx,
        ))
        .child(demo_card(
            "drawer-demo-resizable",
            if is_zh {
                "可调整大小 (resizable)"
            } else {
                "Resizable Drawer"
            },
            "Enable `resizable_bounds(\"20%\", \"80%\")` for 1:1 edge-drag resizing with Escape rollback.",
            build_resizable(&ds, cx),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "Drawer 属性"
            } else {
                "Drawer Attributes"
            },
            DRAWER_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    let ds = read_state(cx);
    Some(match demo_id {
        "basic-usage" => build_basic_usage(&ds, cx),
        "no-title" => build_no_title(&ds, cx),
        "nested-drawer" => build_nested_drawer(&ds, cx),
        "customization-header" => build_customization_header(&ds, cx),
        "customization-content" => build_customization_content(&ds, cx),
        "modal" => build_modal(&ds, cx),
        "resizable" => build_resizable(&ds, cx),
        _ => return None,
    })
}

fn build_basic_usage(ds: &DrawerDocState, cx: &UiCtx) -> El {
    let dir_store = cx.store().clone();
    let dir_group = RadioGroup::new()
        .key("drawer-dir-group")
        .model_value(placement_as_str(ds.direction))
        .gap(12.0)
        .radios(DIRECTIONS.into_iter().map(|(_dir, label, short)| {
            Radio::new(label)
                .key(format!("drawer-dir-{short}"))
                .value(short)
        }))
        .on_change_any(move |_, val, _| {
            let next_dir = placement_from_str(val);
            dir_store.update(
                DRAWER_DOC_SCOPE,
                DRAWER_DOC_KEY,
                DrawerDocState::default,
                |st| {
                    st.direction = next_dir;
                    st.last_event = format!("direction -> {val}");
                },
            );
        })
        .build(cx);

    let open_btn = Button::new("open")
        .key("drawer-basic-open")
        .primary()
        .on_press_handler(mutate(cx, |st| {
            st.basic_open = true;
            st.last_event = "Opened basic drawer".into();
        }))
        .build(cx);

    let footer_btn = Button::new("with footer")
        .key("drawer-footer-open")
        .primary()
        .on_press_handler(mutate(cx, |st| {
            st.footer_open = true;
            st.last_event = "Opened footer drawer".into();
        }))
        .build(cx);

    let basic_drawer = Drawer::new()
        .key("drawer-basic-instance")
        .open(ds.basic_open)
        .direction(ds.direction)
        .title("I am the title")
        .focus_return("drawer-basic-open")
        .body("Hi, there!")
        .on_close_handler(mutate(cx, |st| {
            st.basic_open = false;
            st.last_event = "Closed basic drawer".into();
        }))
        .build(cx);

    let choice = ds.footer_choice;
    let footer_cx_store = cx.store().clone();
    let footer_drawer = Drawer::new()
        .key("drawer-footer-instance")
        .open(ds.footer_open)
        .direction(ds.direction)
        .focus_return("drawer-footer-open")
        .header("set title by slot")
        .body(Slot::render(move |inner_cx| {
            let s = footer_cx_store.clone();
            RadioGroup::new()
                .key("drawer-footer-radio-group")
                .model_value(if choice == 0 { "Option 1" } else { "Option 2" })
                .size(ComponentSize::Large)
                .radio(
                    Radio::new("Option 1")
                        .key("drawer-footer-opt-0")
                        .value("Option 1"),
                )
                .radio(
                    Radio::new("Option 2")
                        .key("drawer-footer-opt-1")
                        .value("Option 2"),
                )
                .on_change_any(move |_, val, _| {
                    let idx = usize::from(val == "Option 2");
                    let label = val.to_owned();
                    s.update(
                        DRAWER_DOC_SCOPE,
                        DRAWER_DOC_KEY,
                        DrawerDocState::default,
                        |st| {
                            st.footer_choice = idx;
                            st.last_event = format!("Selected {label}");
                        },
                    );
                })
                .build(inner_cx)
        }))
        .footer({
            let cancel_h = mutate(cx, |st| {
                st.footer_open = false;
                st.last_event = "Cancelled footer drawer".into();
            });
            let confirm_h = mutate(cx, move |st| {
                st.footer_open = false;
                st.last_event = format!("Confirmed Option {}", st.footer_choice + 1);
            });
            Slot::render(move |inner_cx| {
                row()
                    .gap(8.0)
                    .child(
                        Button::new("cancel")
                            .key("drawer-footer-cancel")
                            .on_press_handler(cancel_h.clone())
                            .build(inner_cx),
                    )
                    .child(
                        Button::new("confirm")
                            .key("drawer-footer-confirm")
                            .primary()
                            .on_press_handler(confirm_h.clone())
                            .build(inner_cx),
                    )
            })
        })
        .on_close_handler(mutate(cx, |st| {
            st.footer_open = false;
            st.last_event = "Closed footer drawer".into();
        }))
        .build(cx);

    row()
        .w_full()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(dir_group)
        .child(open_btn)
        .child(footer_btn)
        .child(basic_drawer)
        .child(footer_drawer)
}

fn build_no_title(ds: &DrawerDocState, cx: &UiCtx) -> El {
    let open_btn = Button::new("open")
        .key("drawer-no-title-open")
        .primary()
        .on_press_handler(mutate(cx, |st| {
            st.no_title_open = true;
            st.last_event = "Opened headerless drawer".into();
        }))
        .build(cx);

    let drawer = Drawer::new()
        .key("drawer-no-title-instance")
        .open(ds.no_title_open)
        .title("I am the title")
        .with_header(false)
        .focus_return("drawer-no-title-open")
        .body("Hi there!")
        .on_close_handler(mutate(cx, |st| {
            st.no_title_open = false;
            st.last_event = "Closed headerless drawer".into();
        }))
        .build(cx);

    row().child(open_btn).child(drawer)
}

fn build_nested_drawer(ds: &DrawerDocState, cx: &UiCtx) -> El {
    let open_btn = Button::new("open")
        .key("drawer-nested-open")
        .primary()
        .on_press_handler(mutate(cx, |st| {
            st.nested_outer_open = true;
            st.last_event = "Opened outer drawer".into();
        }))
        .build(cx);

    let open_inner_h = mutate(cx, |st| {
        st.nested_inner_open = true;
        st.last_event = "Opened inner drawer".into();
    });

    let outer = Drawer::new()
        .key("drawer-nested-outer")
        .open(ds.nested_outer_open)
        .title("I'm outer Drawer")
        .size("50%")
        .focus_return("drawer-nested-open")
        .body(Slot::render(move |inner_cx| {
            Button::new("Click me!")
                .key("drawer-nested-inner-btn")
                .on_press_handler(open_inner_h.clone())
                .build(inner_cx)
        }))
        .on_close_handler(mutate(cx, |st| {
            st.nested_outer_open = false;
            st.nested_inner_open = false;
            st.last_event = "Closed outer drawer".into();
        }))
        .build(cx);

    let inner = Drawer::new()
        .key("drawer-nested-inner")
        .open(ds.nested_inner_open)
        .title("I'm inner Drawer")
        .focus_return("drawer-nested-inner-btn")
        .body("_(:зゝ∠)_")
        .on_close_handler(mutate(cx, |st| {
            st.nested_inner_open = false;
            st.last_event = "Closed inner drawer".into();
        }))
        .build(cx);

    row().child(open_btn).child(outer).child(inner)
}

fn build_customization_header(ds: &DrawerDocState, cx: &UiCtx) -> El {
    let open_btn = Button::new("Open Drawer with customized header")
        .key("drawer-cus-header-open")
        .on_press_handler(mutate(cx, |st| {
            st.custom_header_open = true;
            st.last_event = "Opened custom header drawer".into();
        }))
        .build(cx);

    let drawer = Drawer::new()
        .key("drawer-cus-header-instance")
        .open(ds.custom_header_open)
        .show_close(false)
        .focus_return("drawer-cus-header-open")
        .header_with(|inner_cx, close| {
            let theme = inner_cx.theme();
            row()
                .w_full()
                .justify_between()
                .center_y()
                .gap(12.0)
                .child(
                    text("This is a custom header!")
                        .grow(1.0)
                        .min_w(0.0)
                        .font(theme.heading(4))
                        .color(theme.text_color_primary),
                )
                .child(
                    Button::new("Close")
                        .key("drawer-cus-header-close")
                        .danger()
                        .icon(&icons::CIRCLE_CLOSE_FILLED)
                        .on_press_handler(close)
                        .build(inner_cx),
                )
        })
        .body("This is drawer content.")
        .on_close_handler(mutate(cx, |st| {
            st.custom_header_open = false;
            st.last_event = "Closed custom header drawer".into();
        }))
        .build(cx);

    row().child(open_btn).child(drawer)
}

fn build_customization_content(ds: &DrawerDocState, cx: &UiCtx) -> El {
    let grid_rows = [
        ("2016-05-02", "Peter Parker", "Queens, New York City"),
        ("2016-05-04", "Peter Parker", "Queens, New York City"),
        ("2016-05-01", "Peter Parker", "Queens, New York City"),
        ("2016-05-03", "Peter Parker", "Queens, New York City"),
    ];

    let table_btn = Button::new("Open Drawer with nested table")
        .key("drawer-table-open")
        .text(true)
        .on_press_handler(mutate(cx, |st| {
            st.table_open = true;
            st.last_event = "Opened table drawer".into();
        }))
        .build(cx);

    let form_btn = Button::new("Open Drawer with nested form")
        .key("drawer-form-open")
        .text(true)
        .on_press_handler(mutate(cx, |st| {
            st.form_open = true;
            st.form_loading = false;
            st.last_event = "Opened form drawer".into();
        }))
        .build(cx);

    let table_drawer = Drawer::new()
        .key("drawer-table-instance")
        .open(ds.table_open)
        .direction(DrawerPlacement::Right)
        .size("50%")
        .title("I have a nested table inside!")
        .focus_return("drawer-table-open")
        .body(Slot::render(move |inner_cx| {
            let t = inner_cx.theme();
            let header = row()
                .w_full()
                .px(12.0)
                .py(10.0)
                .gap(12.0)
                .fill(t.fill_color_light)
                .border_sides([0.0, 0.0, 1.0, 0.0], t.border_color_lighter)
                .child(text("Date").w(110.0).shrink_by(0.0).font(t.font_strong()).color(t.text_color_regular))
                .child(text("Name").w(130.0).shrink_by(0.0).font(t.font_strong()).color(t.text_color_regular))
                .child(text("Address").grow(1.0).min_w(0.0).font(t.font_strong()).color(t.text_color_regular));
            let mut tbl = col()
                .w_full()
                .border(1.0, t.border_color_lighter)
                .radius(t.border_radius_base)
                .child(header);
            for (date, name, addr) in grid_rows {
                tbl = tbl.child(
                    row()
                        .w_full()
                        .px(12.0)
                        .py(10.0)
                        .gap(12.0)
                        .border_sides([0.0, 0.0, 1.0, 0.0], t.border_color_lighter)
                        .child(text(date).w(110.0).shrink_by(0.0).font(t.font_sm()).color(t.text_color_regular))
                        .child(text(name).w(130.0).shrink_by(0.0).font(t.font_sm()).color(t.text_color_regular))
                        .child(
                            text(addr)
                                .grow(1.0)
                                .min_w(0.0)
                                .font(t.font_sm())
                                .color(t.text_color_regular)
                                .wrap(),
                        ),
                );
            }
            tbl
        }))
        .on_close_handler(mutate(cx, |st| {
            st.table_open = false;
            st.last_event = "Closed table drawer".into();
        }))
        .build(cx);

    let loading = ds.form_loading;
    let cancel_form_h = mutate(cx, |st| {
        st.form_loading = false;
        st.form_open = false;
        st.last_event = "Cancelled form drawer".into();
    });
    let submit_form_h = mutate(cx, |st| {
        if st.form_loading {
            st.form_loading = false;
            st.form_open = false;
            st.last_event = "Submitted form drawer".into();
        } else {
            st.form_loading = true;
            st.last_event = "Submitting form (click again to finish)".into();
        }
    });
    let form_drawer = Drawer::new()
        .key("drawer-form-instance")
        .open(ds.form_open)
        .direction(DrawerPlacement::Left)
        .title("I have a nested form inside!")
        .focus_return("drawer-form-open")
        .body(Slot::render(move |inner_cx| {
            let t = inner_cx.theme();
            let field_row = |label: &'static str, value: &'static str| {
                row()
                    .w_full()
                    .center_y()
                    .gap(12.0)
                    .child(
                        text(label)
                            .w(68.0)
                            .font(t.font_sm())
                            .color(t.text_color_regular),
                    )
                    .child(
                        row()
                            .grow(1.0)
                            .min_w(0.0)
                            .h(32.0)
                            .px(10.0)
                            .center_y()
                            .radius(t.border_radius_base)
                            .fill(t.fill_color_blank)
                            .border(1.0, t.border_color)
                            .child(text(value).font(t.font_sm()).color(t.text_color_placeholder)),
                    )
            };
            col()
                .w_full()
                .gap(16.0)
                .child(field_row("Name", "Peter Parker"))
                .child(field_row("Area", "Please select activity area"))
        }))
        .footer(Slot::render(move |inner_cx| {
            row()
                .gap(8.0)
                .child(
                    Button::new("Cancel")
                        .key("drawer-form-cancel")
                        .on_press_handler(cancel_form_h.clone())
                        .build(inner_cx),
                )
                .child(
                    Button::new(if loading { "Submitting ..." } else { "Submit" })
                        .key("drawer-form-submit")
                        .primary()
                        .loading(loading)
                        .on_press_handler(submit_form_h.clone())
                        .build(inner_cx),
                )
        }))
        .on_close_handler(mutate(cx, |st| {
            if !st.form_loading {
                st.form_open = false;
                st.last_event = "Closed form drawer".into();
            }
        }))
        .build(cx);

    row()
        .flex_wrap()
        .gap(12.0)
        .child(table_btn)
        .child(form_btn)
        .child(table_drawer)
        .child(form_drawer)
}

fn build_modal(ds: &DrawerDocState, cx: &UiCtx) -> El {
    let open_btn = Button::new("Open the modal Drawer")
        .key("drawer-modal-open")
        .plain(true)
        .on_press_handler(mutate(cx, |st| {
            st.modal_open = true;
            st.last_event = "Opened penetrable drawer".into();
        }))
        .build(cx);

    let bg_btn = Button::new(format!("Background clicks: {}", ds.modal_bg_clicks))
        .key("drawer-modal-bg-btn")
        .size(ComponentSize::Small)
        .on_press_handler(mutate(cx, |st| {
            st.modal_bg_clicks += 1;
            st.last_event = format!("Background click #{}", st.modal_bg_clicks);
        }))
        .build(cx);

    let cancel_h = mutate(cx, |st| {
        st.modal_open = false;
        st.last_event = "Cancelled modal drawer".into();
    });
    let confirm_h = mutate(cx, |st| {
        st.modal_open = false;
        st.last_event = "Confirmed modal drawer".into();
    });

    let drawer = Drawer::new()
        .key("drawer-modal-instance")
        .open(ds.modal_open)
        .modal(false)
        .modal_penetrable(true)
        .focus_return("drawer-modal-open")
        .body("It's a modal Drawer")
        .footer(Slot::render(move |inner_cx| {
            row()
                .gap(8.0)
                .child(
                    Button::new("Cancel")
                        .key("drawer-modal-cancel")
                        .on_press_handler(cancel_h.clone())
                        .build(inner_cx),
                )
                .child(
                    Button::new("Confirm")
                        .key("drawer-modal-confirm")
                        .primary()
                        .on_press_handler(confirm_h.clone())
                        .build(inner_cx),
                )
        }))
        .on_close_handler(mutate(cx, |st| {
            st.modal_open = false;
            st.last_event = "Closed modal drawer".into();
        }))
        .build(cx);

    row()
        .flex_wrap()
        .gap(12.0)
        .center_y()
        .child(open_btn)
        .child(bg_btn)
        .child(drawer)
}

fn build_resizable(ds: &DrawerDocState, cx: &UiCtx) -> El {
    let dir_btns = [
        ("ttb", "top"),
        ("rtl", "right"),
        ("btt", "bottom"),
        ("ltr", "left"),
    ];

    let rz_store = cx.store().clone();
    let controls = RadioGroup::new()
        .key("drawer-rz-group")
        .model_value(if ds.resizable_open {
            placement_as_str(ds.resizable_direction)
        } else {
            ""
        })
        .buttons(dir_btns.into_iter().map(|(short, label)| {
            RadioButton::new(label)
                .key(format!("drawer-rz-{label}"))
                .value(short)
        }))
        .on_change_any(move |_, val, _| {
            let next_dir = placement_from_str(val);
            let label = match next_dir {
                DrawerPlacement::Top => "top",
                DrawerPlacement::Right => "right",
                DrawerPlacement::Bottom => "bottom",
                DrawerPlacement::Left => "left",
            };
            rz_store.update(
                DRAWER_DOC_SCOPE,
                DRAWER_DOC_KEY,
                DrawerDocState::default,
                |st| {
                    st.resizable_direction = next_dir;
                    st.resizable_open = true;
                    st.last_event = format!("Opened resizable {label} drawer");
                },
            );
        })
        .build(cx);

    let drawer = Drawer::new()
        .key("drawer-resizable-instance")
        .open(ds.resizable_open)
        .direction(ds.resizable_direction)
        .resizable_bounds("20%", "80%")
        .title("Resizable Drawer")
        .body("This is drawer content.")
        .on_close_handler(mutate(cx, |st| {
            st.resizable_open = false;
            st.last_event = "Closed resizable drawer".into();
        }))
        .build(cx);

    col().w_full().gap(12.0).child(controls).child(drawer)
}

const DRAWER_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "open", desc: "Controlled visibility state (`modelValue`)", ty: "bool", default: "uncontrolled (false)" },
    ApiRow { name: "default_open", desc: "Initial open state in uncontrolled mode", ty: "bool", default: "false" },
    ApiRow { name: "title", desc: "Drawer header title text", ty: "String", default: "None" },
    ApiRow { name: "direction", desc: "Edge from which the Drawer opens", ty: "DrawerPlacement", default: "Right" },
    ApiRow { name: "size", desc: "Panel extent (`\"30%\"`, `\"360px\"`, or `f32`)", ty: "DrawerSize", default: "\"30%\"" },
    ApiRow { name: "with_header", desc: "Show or hide the header bar", ty: "bool", default: "true" },
    ApiRow { name: "show_close", desc: "Show or hide the header close button", ty: "bool", default: "true" },
    ApiRow { name: "modal", desc: "Render the dimmed backdrop mask", ty: "bool", default: "true" },
    ApiRow { name: "modal_fade", desc: "Fade backdrop mask on enter/exit", ty: "bool", default: "true" },
    ApiRow { name: "modal_penetrable", desc: "Allow clicks behind when `modal(false)`", ty: "bool", default: "false" },
    ApiRow { name: "close_on_click_modal", desc: "Close when clicking the backdrop mask", ty: "bool", default: "true" },
    ApiRow { name: "close_on_press_escape", desc: "Close when pressing Escape", ty: "bool", default: "true" },
    ApiRow { name: "resizable", desc: "Enable edge-drag resizing (`DragSession`)", ty: "bool", default: "false" },
    ApiRow { name: "resizable_bounds", desc: "Enable resizing clamped to `(min, max)`", ty: "(DrawerSize, DrawerSize)", default: "None" },
    ApiRow { name: "header", desc: "Custom header slot", ty: "Slot", default: "None" },
    ApiRow { name: "header_with", desc: "Custom header render closure with `close` handler", ty: "Fn(&UiCtx, TxHandler)", default: "None" },
    ApiRow { name: "body", desc: "Scrollable body content slot", ty: "Slot", default: "None" },
    ApiRow { name: "footer", desc: "Right-aligned footer slot", ty: "Slot", default: "None" },
    ApiRow { name: "focus_return", desc: "Key to restore focus to on close", ty: "String", default: "None" },
    ApiRow { name: "close_label", desc: "Close button aria-label override", ty: "Option<String>", default: "locale.drawer.close" },
    ApiRow { name: "on_close", desc: "Callback fired when close is requested", ty: "Fn(&mut S) / any", default: "None" },
];
