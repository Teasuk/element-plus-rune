//! Interactive Element Plus `2.14.10` `Statistic` & `Countdown` documentation page.
//!
//! Mirrors `.ref/element-plus/docs/examples/statistic/{basic,countdown,card}.vue` plus an
//! interactive `formatting` showcase exercising precision, separators, and tabular numerals.

use element_plus_rune::basic::{Button, Col, Row};
use element_plus_rune::data::statistic::{Countdown, Statistic};
use element_plus_rune::feedback::Tooltip;
use element_plus_rune::icons;
use element_plus_rune::prelude::*;
use rune::{Align, El, col, row, text};

use crate::docs::{ApiRow, api_table, demo_card, doc_header, pill_badge};
use crate::routes::RouteMeta;
use crate::state::GalleryState;

const BASIC_TX_KEY: &str = "ep-gallery/statistic/basic-tx";
const COUNTDOWN_STATE_KEY: &str = "ep-gallery/statistic/countdown-state";
const FORMAT_STATE_KEY: &str = "ep-gallery/statistic/format-state";

const VIP_INITIAL_MS: i64 = 48 * 60 * 60 * 1000;
const GRAB_INITIAL_MS: i64 = 7 * 60 * 60 * 1000;
const NEXT_MONTH_INITIAL_MS: i64 = 12 * 24 * 60 * 60 * 1000 + 5 * 60 * 60 * 1000 + 42 * 60 * 1000;

#[derive(Clone, Debug, PartialEq, Eq)]
struct CountdownDemoState {
    vip_ms: i64,
    running: bool,
    finish_count: usize,
    last_event: String,
}

impl Default for CountdownDemoState {
    fn default() -> Self {
        Self {
            vip_ms: VIP_INITIAL_MS,
            running: false, // Paused by default for 0 FPS static snaps.
            finish_count: 0,
            last_event: "paused".to_owned(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct FormatDemoState {
    precision: usize,
    group_sep_idx: usize,
    decimal_sep_idx: usize,
}

impl Default for FormatDemoState {
    fn default() -> Self {
        Self {
            precision: 2,
            group_sep_idx: 0,
            decimal_sep_idx: 0,
        }
    }
}

const GROUP_SEPS: [(&str, &str); 3] = [(",", "Comma (,)"), (" ", "Space ( )"), ("", "None")];
const DECIMAL_SEPS: [(&str, &str); 2] = [(".", "Dot (.)"), (",", "Comma (,)")];

pub fn render(route: &RouteMeta, _s: &GalleryState, cx: &UiCtx) -> El {
    let is_zh = element_plus_rune::locale::is_zh_cn_tag(cx.locale().lang_tag());
    let subtitle = if is_zh {
        "展示统计数值与倒计时，完整对齐 Element Plus 2.14.10 的排版、等宽数字 ('tnum' 1)、格式化与停止态 0 FPS 静止保证。"
    } else {
        "Displays statistical values and countdowns matching Element Plus 2.14.10 typography, tabular numerals ('tnum' 1), formatting, and 0 FPS idle when stopped."
    };

    col()
        .key("ep-doc-statistic")
        .w_full()
        .min_w(0.0)
        .gap(20.0)
        .child(doc_header(route, subtitle, cx))
        .child(demo_card(
            "statistic-demo-basic",
            if is_zh {
                "基础用法 (basic)"
            } else {
                "Basic usage"
            },
            "Highlight metrics with optional title/prefix/suffix icon slots and interactive value updates using tabular numerals.",
            build_basic(cx),
            cx,
        ))
        .child(demo_card(
            "statistic-demo-countdown",
            if is_zh {
                "倒计时 (countdown)"
            } else {
                "Countdown"
            },
            "Format durations with `HH:mm:ss` or `DD [days] HH:mm:ss`. Paused by default for 0 FPS static snapshots; use Reset, Step, or Finish to interact.",
            build_countdown(cx),
            cx,
        ))
        .child(demo_card(
            "statistic-demo-card",
            if is_zh {
                "卡片用法 (card)"
            } else {
                "Card usage"
            },
            "Combine `Statistic` (28px value) with `Tooltip` info icons and trend footers on `bg_color_overlay` cards.",
            build_card(cx),
            cx,
        ))
        .child(demo_card(
            "statistic-demo-formatting",
            if is_zh {
                "精度与分隔符 (formatting)"
            } else {
                "Precision & Separators"
            },
            "Interactively adjust `precision` (truncated, zero-padded), `group_separator`, `decimal_separator`, and millisecond countdown formatting.",
            build_formatting(cx),
            cx,
        ))
        .child(api_table(
            if is_zh {
                "Statistic 属性"
            } else {
                "Statistic Attributes"
            },
            STATISTIC_API_ROWS,
            cx,
        ))
        .child(api_table(
            if is_zh {
                "Countdown 属性"
            } else {
                "Countdown Attributes"
            },
            COUNTDOWN_API_ROWS,
            cx,
        ))
}

pub fn render_demo(demo_id: &str, _s: &GalleryState, cx: &UiCtx) -> Option<El> {
    Some(match demo_id {
        "basic" => build_basic(cx),
        "countdown" => build_countdown(cx),
        "card" => build_card(cx),
        "formatting" => build_formatting(cx),
        _ => return None,
    })
}

fn build_basic(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let tx_val = cx
        .store()
        .get::<f64>(cx.scope(), BASIC_TX_KEY)
        .unwrap_or(172_000.0);

    let store_zero = cx.store().clone();
    let scope_zero = cx.scope().to_owned();
    let store_inc = cx.store().clone();
    let scope_inc = cx.scope().to_owned();
    let store_reset = cx.store().clone();
    let scope_reset = cx.scope().to_owned();

    let icon_color = theme.text_color_regular;
    let ratio_title = row()
        .center_y()
        .gap(4.0)
        .child(text("Ratio of men to women").font(theme.font_extra_small()).color(icon_color))
        .child(ElIcon::new(&icons::catalog::MALE).size(12.0).color(icon_color).build(cx));

    let grid = Row::new()
        .key("stat-basic-row")
        .gutter(16.0)
        .wrap(true)
        .col(
            Col::new(6).xs(24).sm(12).md(6).child(
                col().w_full().align(Align::Center).pb(12.0).child(
                    Statistic::new(268_500.0)
                        .key("stat-basic-dau")
                        .title("Daily active users")
                        .center()
                        .build(cx),
                ),
            ),
        )
        .col(
            Col::new(6).xs(24).sm(12).md(6).child(
                col().w_full().align(Align::Center).pb(12.0).child(
                    Statistic::new(138.0)
                        .key("stat-basic-ratio")
                        .title(ratio_title)
                        .suffix("/100")
                        .center()
                        .build(cx),
                ),
            ),
        )
        .col(
            Col::new(6).xs(24).sm(12).md(6).child(
                col().w_full().align(Align::Center).pb(12.0).child(
                    Statistic::new(tx_val)
                        .key("stat-basic-tx")
                        .title("Total Transactions")
                        .center()
                        .build(cx),
                ),
            ),
        )
        .col(
            Col::new(6).xs(24).sm(12).md(6).child(
                col().w_full().align(Align::Center).pb(12.0).child(
                    Statistic::new(562.0)
                        .key("stat-basic-feedback")
                        .title("Feedback number")
                        .suffix(
                            ElIcon::new(&icons::catalog::CHAT_LINE_ROUND)
                                .size(18.0)
                                .color(theme.text_color_primary)
                                .build(cx),
                        )
                        .center()
                        .build(cx),
                ),
            ),
        )
        .build(cx);

    let controls = row()
        .flex_wrap()
        .gap(8.0)
        .justify_center()
        .center_y()
        .child(
            Button::new("0")
                .key("stat-basic-set-zero")
                .size(ComponentSize::Small)
                .on_press_any(move |_| store_zero.set(&scope_zero, BASIC_TX_KEY, 0.0_f64))
                .build(cx),
        )
        .child(
            Button::new("+1,250")
                .key("stat-basic-inc")
                .size(ComponentSize::Small)
                .on_press_any(move |_| {
                    store_inc.update_in_place(
                        &scope_inc,
                        BASIC_TX_KEY,
                        || 172_000.0_f64,
                        |v| *v += 1_250.0,
                    );
                })
                .build(cx),
        )
        .child(
            Button::new("Reset 172,000")
                .key("stat-basic-reset")
                .size(ComponentSize::Small)
                .primary()
                .plain(true)
                .on_press_any(move |_| store_reset.set(&scope_reset, BASIC_TX_KEY, 172_000.0_f64))
                .build(cx),
        );

    col().w_full().gap(12.0).child(grid).child(controls)
}

fn build_countdown(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = cx
        .store()
        .get::<CountdownDemoState>(cx.scope(), COUNTDOWN_STATE_KEY)
        .unwrap_or_default();

    let st_reset = cx.store().clone();
    let sc_reset = cx.scope().to_owned();
    let st_toggle = cx.store().clone();
    let sc_toggle = cx.scope().to_owned();
    let st_step_s = cx.store().clone();
    let sc_step_s = cx.scope().to_owned();
    let st_step_h = cx.store().clone();
    let sc_step_h = cx.scope().to_owned();
    let st_fin_btn = cx.store().clone();
    let sc_fin_btn = cx.scope().to_owned();
    let st_fin_cb = cx.store().clone();
    let sc_fin_cb = cx.scope().to_owned();

    let month_title = row()
        .center_y()
        .gap(4.0)
        .child(
            ElIcon::new(&icons::CALENDAR)
                .size(12.0)
                .color(theme.text_color_regular)
                .build(cx),
        )
        .child(
            text("Still to go until next month")
                .font(theme.font_extra_small())
                .color(theme.text_color_regular),
        );

    let grid = Row::new()
        .key("stat-cd-row")
        .gutter(16.0)
        .wrap(true)
        .col(
            Col::new(8).xs(24).sm(12).md(8).child(
                col().w_full().align(Align::Center).pb(12.0).child(
                    Countdown::new(GRAB_INITIAL_MS)
                        .key("stat-cd-grab")
                        .title("Start to grab")
                        .running(false)
                        .center()
                        .build(cx),
                ),
            ),
        )
        .col(
            Col::new(8).xs(24).sm(12).md(8).child(
                col()
                    .w_full()
                    .align(Align::Center)
                    .gap(8.0)
                    .pb(12.0)
                    .child(
                        Countdown::new(st.vip_ms)
                            .key("stat-cd-vip")
                            .title("Remaining VIP time")
                            .format("HH:mm:ss")
                            .running(st.running)
                            .on_finish_any(move |_| {
                                st_fin_cb.update_in_place(
                                    &sc_fin_cb,
                                    COUNTDOWN_STATE_KEY,
                                    CountdownDemoState::default,
                                    |d| {
                                        d.finish_count += 1;
                                        d.running = false;
                                        d.last_event = "finish".to_owned();
                                    },
                                );
                            })
                            .center()
                            .build(cx),
                    )
                    .child(
                        row().w_full().justify_center().child(
                            Button::new("Reset")
                                .key("stat-cd-reset-btn")
                                .primary()
                                .size(ComponentSize::Small)
                                .on_press_any(move |_| {
                                    st_reset.update_in_place(
                                        &sc_reset,
                                        COUNTDOWN_STATE_KEY,
                                        CountdownDemoState::default,
                                        |d| {
                                            d.vip_ms = VIP_INITIAL_MS;
                                            d.running = false;
                                            d.last_event = "reset".to_owned();
                                        },
                                    );
                                })
                                .build(cx),
                        ),
                    ),
            ),
        )
        .col(
            Col::new(8).xs(24).sm(12).md(8).child(
                col()
                    .w_full()
                    .align(Align::Center)
                    .gap(8.0)
                    .pb(12.0)
                    .child(
                        Countdown::new(NEXT_MONTH_INITIAL_MS)
                            .key("stat-cd-month")
                            .title(month_title)
                            .format("DD [days] HH:mm:ss")
                            .running(false)
                            .center()
                            .build(cx),
                    )
                    .child(
                        text("Format: DD [days] HH:mm:ss")
                            .font(theme.font_extra_small())
                            .color(theme.text_color_secondary),
                    ),
            ),
        )
        .build(cx);

    let toggle_label = if st.running { "Pause" } else { "Arm Wake" };
    let toggle_icon = if st.running {
        &icons::catalog::VIDEO_PAUSE
    } else {
        &icons::catalog::VIDEO_PLAY
    };

    let controls = row()
        .flex_wrap()
        .gap(8.0)
        .justify_center()
        .center_y()
        .child(
            Button::new(toggle_label)
                .key("stat-cd-toggle-btn")
                .size(ComponentSize::Small)
                .icon(toggle_icon)
                .on_press_any(move |_| {
                    st_toggle.update_in_place(
                        &sc_toggle,
                        COUNTDOWN_STATE_KEY,
                        CountdownDemoState::default,
                        |d| {
                            d.running = !d.running;
                            d.last_event = if d.running { "running" } else { "paused" }.to_owned();
                        },
                    );
                })
                .build(cx),
        )
        .child(
            Button::new("-1s")
                .key("stat-cd-step-s")
                .size(ComponentSize::Small)
                .on_press_any(move |_| {
                    st_step_s.update_in_place(
                        &sc_step_s,
                        COUNTDOWN_STATE_KEY,
                        CountdownDemoState::default,
                        |d| {
                            d.vip_ms = (d.vip_ms - 1_000).max(0);
                            d.last_event = "step -1s".to_owned();
                        },
                    );
                })
                .build(cx),
        )
        .child(
            Button::new("-1h")
                .key("stat-cd-step-h")
                .size(ComponentSize::Small)
                .on_press_any(move |_| {
                    st_step_h.update_in_place(
                        &sc_step_h,
                        COUNTDOWN_STATE_KEY,
                        CountdownDemoState::default,
                        |d| {
                            d.vip_ms = (d.vip_ms - 3_600_000).max(0);
                            d.last_event = "step -1h".to_owned();
                        },
                    );
                })
                .build(cx),
        )
        .child(
            Button::new("Finish (0)")
                .key("stat-cd-finish-btn")
                .size(ComponentSize::Small)
                .danger()
                .plain(true)
                .on_press_any(move |_| {
                    st_fin_btn.update_in_place(
                        &sc_fin_btn,
                        COUNTDOWN_STATE_KEY,
                        CountdownDemoState::default,
                        |d| {
                            d.vip_ms = 0;
                            d.running = true;
                            d.last_event = "trigger finish".to_owned();
                        },
                    );
                })
                .build(cx),
        )
        .child(pill_badge(
            &format!("state: {} · finish: {}", st.last_event, st.finish_count),
            if st.running {
                theme.warning.light_9
            } else {
                theme.success.light_9
            },
            if st.running {
                theme.warning.base
            } else {
                theme.success.base
            },
            None,
            cx,
        ));

    col().w_full().gap(12.0).child(grid).child(controls)
}

fn build_stat_card(
    key: &str,
    title: &str,
    tooltip: Option<&str>,
    value: f64,
    footer_label: &str,
    delta_text: &str,
    positive: bool,
    show_arrow: bool,
    cx: &UiCtx,
) -> El {
    let theme = cx.theme();
    let delta_color = if positive {
        theme.success.base
    } else {
        theme.danger.base
    };
    let delta_icon = if positive {
        &icons::CARET_TOP
    } else {
        &icons::CARET_BOTTOM
    };

    let mut title_row = row().center_y().gap(4.0).child(
        text(title)
            .font(theme.font_extra_small())
            .color(theme.text_color_regular),
    );
    if let Some(tip) = tooltip {
        let tip_icon = ElIcon::new(&icons::WARNING)
            .size(12.0)
            .color(theme.text_color_regular)
            .build(cx);
        let tip_el = Tooltip::new(tip, tip_icon)
            .key(format!("{key}-tip"))
            .dark()
            .placement(Placement::Top)
            .build(cx);
        title_row = title_row.child(tip_el);
    }

    let mut footer = row()
        .w_full()
        .flex_wrap()
        .justify_between()
        .center_y()
        .gap(8.0)
        .child(
            row()
                .center_y()
                .gap(4.0)
                .child(
                    text(footer_label)
                        .font(theme.font_extra_small())
                        .color(theme.text_color_regular),
                )
                .child(
                    row()
                        .center_y()
                        .gap(2.0)
                        .child(text(delta_text).font(theme.font_extra_small()).color(delta_color))
                        .child(ElIcon::new(delta_icon).size(12.0).color(delta_color).build(cx)),
                ),
        );

    if show_arrow {
        footer = footer.child(
            ElIcon::new(&icons::ARROW_RIGHT)
                .size(14.0)
                .color(theme.text_color_regular)
                .build(cx),
        );
    }

    col()
        .key(key.to_owned())
        .w_full()
        .padding(20.0)
        .radius(theme.border_radius_base)
        .fill(theme.bg_color_overlay)
        .gap(16.0)
        .child(
            Statistic::new(value)
                .key(format!("{key}-stat"))
                .title(title_row)
                .content_font_size(28.0)
                .build(cx),
        )
        .child(footer)
}

fn build_card(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let grid = Row::new()
        .key("stat-card-row")
        .gutter(16.0)
        .wrap(true)
        .col(
            Col::new(8).xs(24).sm(12).md(8).child(build_stat_card(
                "stat-card-dau",
                "Daily active users",
                Some("Number of users who logged into the product in one day"),
                98_500.0,
                "than yesterday",
                "24%",
                true,
                false,
                cx,
            )),
        )
        .col(
            Col::new(8).xs(24).sm(12).md(8).child(build_stat_card(
                "stat-card-mau",
                "Monthly Active Users",
                Some("Number of users who logged into the product in one month"),
                693_700.0,
                "month on month",
                "12%",
                false,
                false,
                cx,
            )),
        )
        .col(
            Col::new(8).xs(24).sm(12).md(8).child(build_stat_card(
                "stat-card-tx",
                "New transactions today",
                None,
                72_000.0,
                "than yesterday",
                "16%",
                true,
                true,
                cx,
            )),
        )
        .build(cx);

    col()
        .w_full()
        .padding(16.0)
        .radius(theme.border_radius_base)
        .fill(theme.fill_color)
        .child(grid)
}

fn build_formatting(cx: &UiCtx) -> El {
    let theme = cx.theme();
    let st = cx
        .store()
        .get::<FormatDemoState>(cx.scope(), FORMAT_STATE_KEY)
        .unwrap_or_default();
    let (group_sep, _) = GROUP_SEPS[st.group_sep_idx % GROUP_SEPS.len()];
    let (decimal_sep, _) = DECIMAL_SEPS[st.decimal_sep_idx % DECIMAL_SEPS.len()];

    let st_p = cx.store().clone();
    let sc_p = cx.scope().to_owned();
    let st_g = cx.store().clone();
    let sc_g = cx.scope().to_owned();
    let st_d = cx.store().clone();
    let sc_d = cx.scope().to_owned();

    let preview = Row::new()
        .key("stat-fmt-row")
        .gutter(16.0)
        .wrap(true)
        .col(
            Col::new(8).xs(24).sm(12).md(8).child(
                Statistic::new(268_500.123456)
                    .key("stat-fmt-num")
                    .title("Truncated precision")
                    .prefix("$")
                    .precision(st.precision)
                    .group_separator(group_sep)
                    .decimal_separator(decimal_sep)
                    .build(cx),
            ),
        )
        .col(
            Col::new(8).xs(24).sm(12).md(8).child(
                Statistic::new(98.4)
                    .key("stat-fmt-custom")
                    .title("Custom formatter")
                    .formatter(|v| format!("{v:.1}% uptime"))
                    .value_color(theme.success.base)
                    .build(cx),
            ),
        )
        .col(
            Col::new(8).xs(24).sm(12).md(8).child(
                Countdown::new(2 * 24 * 3_600_000 + 2 * 3_600_000 + 2 * 60_000 + 2_002)
                    .key("stat-fmt-ms")
                    .title("Millisecond format")
                    .format("HH:mm:ss:SSS")
                    .running(false)
                    .build(cx),
            ),
        )
        .build(cx);

    let controls = row()
        .flex_wrap()
        .gap(8.0)
        .center_y()
        .children([0usize, 2, 4, 6].into_iter().map(|p| {
            let store = st_p.clone();
            let scope = sc_p.clone();
            let active = st.precision == p;
            let mut btn = Button::new(format!("precision={p}"))
                .key(format!("stat-fmt-p-{p}"))
                .size(ComponentSize::Small)
                .on_press_any(move |_| {
                    store.update_in_place(&scope, FORMAT_STATE_KEY, FormatDemoState::default, |d| {
                        d.precision = p;
                    });
                });
            if active {
                btn = btn.primary().plain(true);
            }
            btn.build(cx)
        }))
        .child(
            Button::new(format!("group: {}", GROUP_SEPS[st.group_sep_idx % GROUP_SEPS.len()].1))
                .key("stat-fmt-group")
                .size(ComponentSize::Small)
                .on_press_any(move |_| {
                    st_g.update_in_place(&sc_g, FORMAT_STATE_KEY, FormatDemoState::default, |d| {
                        d.group_sep_idx = (d.group_sep_idx + 1) % GROUP_SEPS.len();
                    });
                })
                .build(cx),
        )
        .child(
            Button::new(format!("decimal: {}", DECIMAL_SEPS[st.decimal_sep_idx % DECIMAL_SEPS.len()].1))
                .key("stat-fmt-decimal")
                .size(ComponentSize::Small)
                .on_press_any(move |_| {
                    st_d.update_in_place(&sc_d, FORMAT_STATE_KEY, FormatDemoState::default, |d| {
                        d.decimal_sep_idx = (d.decimal_sep_idx + 1) % DECIMAL_SEPS.len();
                    });
                })
                .build(cx),
        );

    col().w_full().gap(12.0).child(preview).child(controls)
}

const STATISTIC_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "value", desc: "Numerical content", ty: "f64", default: "0.0" },
    ApiRow { name: "title", desc: "Title text or custom slot", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "prefix", desc: "Prefix text or custom slot", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "suffix", desc: "Suffix text or custom slot", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "precision", desc: "Decimal digits (truncated, zero-padded)", ty: "usize", default: "0" },
    ApiRow { name: "group_separator", desc: "Thousandth separator", ty: "String", default: "\",\"" },
    ApiRow { name: "decimal_separator", desc: "Decimal point separator", ty: "String", default: "\".\"" },
    ApiRow { name: "formatter", desc: "Custom value presentation closure", ty: "Fn(f64) -> String", default: "None" },
    ApiRow { name: "value_color", desc: "Override numeric value text color", ty: "Option<Color>", default: "None" },
    ApiRow { name: "value_style", desc: "Override numeric value TextStyle", ty: "Option<TextStyle>", default: "font_tabular(20)" },
    ApiRow { name: "content_font_size", desc: "Content font size in points", ty: "Option<f32>", default: "20.0" },
    ApiRow { name: "content_font_weight", desc: "Content font weight", ty: "Option<f32>", default: "400.0" },
    ApiRow { name: "title_color", desc: "Override title text color", ty: "Option<Color>", default: "text_color_regular" },
    ApiRow { name: "title_font_size", desc: "Title font size in points", ty: "Option<f32>", default: "12.0" },
    ApiRow { name: "align / center", desc: "Horizontal alignment of head and content", ty: "Align", default: "Align::Start" },
];

const COUNTDOWN_API_ROWS: &[ApiRow] = &[
    ApiRow { name: "new / value_ms", desc: "Remaining duration in milliseconds", ty: "i64", default: "0" },
    ApiRow { name: "until_unix_ms", desc: "Target Unix timestamp in milliseconds", ty: "i64", default: "—" },
    ApiRow { name: "now_ms", desc: "Optional deterministic clock override", ty: "Option<i64>", default: "system_now()" },
    ApiRow { name: "format", desc: "Tokens Y/M/D/H/m/s/S + [literal] escaping", ty: "String", default: "\"HH:mm:ss\"" },
    ApiRow { name: "title / prefix / suffix", desc: "Text or custom slots forwarded to Statistic", ty: "Option<Slot>", default: "None" },
    ApiRow { name: "running", desc: "Arm keyed wake timer when remaining > 0", ty: "bool", default: "false (0 FPS)" },
    ApiRow { name: "on_change_any", desc: "Callback receiving remaining milliseconds", ty: "Fn(i64, &mut Tx)", default: "None" },
    ApiRow { name: "on_finish_any", desc: "Callback fired once when reaching 0 while running", ty: "Fn(&mut Tx)", default: "None" },
];
