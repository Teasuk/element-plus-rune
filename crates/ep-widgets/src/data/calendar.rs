//! Element Plus `2.14.10` `Calendar` component (`<el-calendar>`).
//!
//! Mirrors `.ref/element-plus/packages/components/calendar/` and
//! `.ref/element-plus/packages/theme-chalk/src/calendar.scss`:
//! - Strict `data` feature-gate invariant: depends only on `crate::basic::button::{Button, ButtonGroup}`,
//!   `ep_primitives`, and `ep_tokens` (zero `form`/`feedback`/`navigation`/`others` imports).
//! - Reuses [`CalendarDate`] and strictly honors `cx.locale().datepicker`:
//!   `first_day_of_week`, `weeks`, `short_months`, `month_before_year`, `prev_month`, `today`,
//!   `next_month`, `prev_year`, `next_year`, and `year`.
//! - Controlled (`model_value`) and uncontrolled (`WidgetStore`) selection/navigation with zero
//!   `thread_local!` caches.
//! - Supports `range` (`(CalendarDate, CalendarDate)`, up to two consecutive months with
//!   `hide_header` multi-chunk continuation), `controller_type` (`Button` / `Select` with a
//!   lightweight `FieldChrome` + `PopperFrame` + `MenuRow` + `PopupDismiss` dropdown), custom
//!   `header` slot, custom `date_cell` slot, and optional `formatter` for select labels.
//! - Uses `theme.font_tabular(...)` on day numbers and `.keyboard_focus_only()` on header buttons
//!   and day cells, maintaining `0 FPS` idle when settled.

use std::rc::Rc;

use ep_primitives::context::UiCtx;
use ep_primitives::icons::{ARROW_DOWN, ARROW_UP, CHECK, ElIcon};
use ep_primitives::primitives::{
    FieldChrome, MenuFocusState, MenuKeyOutcome, MenuNavItem, MenuNavKind, MenuRow,
    MenuRowPalette, PartModifiers, PopperFrame, PopupDismiss, PopupWidthMode,
    attach_menu_kb_pointer_exit, handle_menu_key,
};
use ep_primitives::store::WidgetStore;
use ep_tokens::calendar::CalendarDate;
use ep_tokens::locale::DatepickerLocale;
use ep_tokens::theme::ElTheme;
use ep_tokens::types::{ComponentSize, Placement, Variant};
use rune::{
    Anim, BoolHandler, Color, Cursor, El, HasPopup, Key, KeyEvent, KeyHandler, ScrollSpec,
    StateAccess, Tx, TxHandler, col, el, row, text,
};

use crate::basic::button::{Button, ButtonGroup};

/// Default day cell height matching `$calendar: ('cell-width': 85px)` in `common/var.scss`.
pub const CALENDAR_CELL_HEIGHT: f32 = 85.0;

const CALENDAR_HEADER_PAD_Y: f32 = 12.0;
const CALENDAR_HEADER_PAD_X: f32 = 20.0;
const CALENDAR_BODY_PAD_TOP: f32 = 12.0;
const CALENDAR_BODY_PAD_X: f32 = 20.0;
const CALENDAR_BODY_PAD_BOTTOM: f32 = 35.0;
const CALENDAR_TH_PAD_Y: f32 = 12.0;
const CALENDAR_DAY_PAD: f32 = 8.0;
const CALENDAR_SELECT_GAP: f32 = 8.0;
const CALENDAR_SELECT_YEAR_WIDTH: f32 = 120.0;
const CALENDAR_SELECT_MONTH_WIDTH: f32 = 72.0;
const CALENDAR_SELECT_POPUP_MAX_H: f32 = 220.0;
const CALENDAR_SELECT_ROW_H: f32 = 28.0;
const DEFAULT_CALENDAR_KEY: &str = "ep-calendar";

/// Type-erased change handler invoked when a date is picked or navigated: `(state, date, tx)`.
pub type CalendarChangeFn = Rc<dyn Fn(StateAccess<'_>, CalendarDate, &mut Tx)>;

/// Custom `#date-cell` slot renderer matching Element Plus `Calendar` `date-cell` scoped slot.
pub type CalendarCellFn = Rc<dyn Fn(&CalendarDateCellData, &UiCtx) -> El>;

/// Custom `#header` slot renderer matching Element Plus `Calendar` `header` scoped slot.
pub type CalendarHeaderFn = Rc<dyn Fn(&CalendarHeaderCtx, &UiCtx) -> El>;

/// Custom option label formatter used when `controller_type` is [`CalendarControllerType::Select`].
pub type CalendarFormatterFn = Rc<dyn Fn(i32, CalendarFormatterType) -> String>;

/// Header navigation controller style matching Element Plus `CalendarProps['controllerType']`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CalendarControllerType {
    /// Previous-month / Today / Next-month button group (`'button'`, default).
    #[default]
    Button,
    /// Year dropdown / Month dropdown / Today button (`'select'`).
    Select,
}

/// Navigation target action matching Element Plus `CalendarDateType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CalendarDateType {
    PrevMonth,
    NextMonth,
    PrevYear,
    NextYear,
    Today,
}

impl CalendarDateType {
    /// Returns the localized label for this navigation action from [`DatepickerLocale`].
    pub fn label(self, dp: &DatepickerLocale) -> &str {
        match self {
            Self::PrevMonth => &dp.prev_month,
            Self::NextMonth => &dp.next_month,
            Self::PrevYear => &dp.prev_year,
            Self::NextYear => &dp.next_year,
            Self::Today => &dp.today,
        }
    }

    /// Resolves the target date relative to `current` and `today`, matching `use-calendar.ts`.
    pub fn resolve(self, current: CalendarDate, today: CalendarDate) -> CalendarDate {
        match self {
            Self::PrevMonth => current.add_months(-1).first_of_month(),
            Self::NextMonth => current.add_months(1).first_of_month(),
            Self::PrevYear => current.add_years(-1).first_of_month(),
            Self::NextYear => current.add_years(1).first_of_month(),
            Self::Today => today,
        }
    }
}

/// Relative month position of a day cell matching Element Plus `date-cell` `data.type`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CalendarCellType {
    PrevMonth,
    CurrentMonth,
    NextMonth,
}

impl CalendarCellType {
    /// Returns Element Plus's canonical slot string (`"prev-month"`, `"current-month"`, `"next-month"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PrevMonth => "prev-month",
            Self::CurrentMonth => "current-month",
            Self::NextMonth => "next-month",
        }
    }
}

/// Formatter target kind matching Element Plus `formatter(value, type)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CalendarFormatterType {
    Year,
    Month,
}

/// Named sub-parts of [`Calendar`] customizable via [`Calendar::part`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CalendarPart {
    Root,
    Header,
    Title,
    Controller,
    Body,
    Table,
    WeekdayHeader,
    Cell,
}

/// Data payload passed to custom `date_cell` renderers (`#date-cell="{ data }"`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarDateCellData {
    pub is_selected: bool,
    pub is_today: bool,
    pub cell_type: CalendarCellType,
    /// ISO date string (`YYYY-MM-DD`).
    pub day: String,
    pub date: CalendarDate,
}

/// Context payload passed to custom `header` renderers (`#header="{ date }"`).
#[derive(Clone)]
pub struct CalendarHeaderCtx {
    /// Localized header title honoring `month_before_year` and `year` suffix.
    pub date: String,
    /// Currently displayed anchor date.
    pub current_date: CalendarDate,
    /// Currently selected day, if any.
    pub selected_day: Option<CalendarDate>,
    /// Whether the calendar is displaying a bounded `range`.
    pub in_range: bool,
    /// State-erased navigation trigger mirroring `calendarRef.value.selectDate(type)`.
    pub select_date: Rc<dyn Fn(StateAccess<'_>, CalendarDateType, &mut Tx)>,
}

impl CalendarHeaderCtx {
    /// Builds a [`TxHandler`] that invokes `select_date` with `target`.
    pub fn select_date_handler(&self, target: CalendarDateType) -> TxHandler {
        let cb = Rc::clone(&self.select_date);
        TxHandler::from_erased(move |s, tx| cb(s, target, tx))
    }
}

/// Internal per-instance uncontrolled state stored inside [`WidgetStore`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct CalendarStoreState {
    selected_day: Option<CalendarDate>,
    year_open: bool,
    month_open: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CalendarGridCell {
    date: CalendarDate,
    cell_type: CalendarCellType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DropdownKind {
    Year,
    Month,
}

#[derive(Clone)]
struct SelectNavItem {
    id: String,
    value: i32,
    label: String,
}

impl MenuNavItem for SelectNavItem {
    fn nav_id(&self) -> &str {
        &self.id
    }

    fn nav_disabled(&self) -> bool {
        false
    }

    fn nav_kind(&self) -> MenuNavKind<'_, Self> {
        MenuNavKind::Leaf
    }
}

#[derive(Clone)]
struct CalendarRuntime {
    store: WidgetStore,
    scope: String,
    key: String,
    controlled: bool,
    on_change: Option<CalendarChangeFn>,
}

impl CalendarRuntime {
    fn pick_date(&self, s: StateAccess<'_>, date: CalendarDate, close_popups: bool, tx: &mut Tx) {
        if !self.controlled || close_popups {
            let controlled = self.controlled;
            self.store.update::<CalendarStoreState>(
                &self.scope,
                &self.key,
                CalendarStoreState::default,
                |st| {
                    if !controlled {
                        st.selected_day = Some(date);
                    }
                    if close_popups {
                        st.year_open = false;
                        st.month_open = false;
                    }
                },
            );
        }
        if let Some(ref cb) = self.on_change {
            cb(s, date, tx);
        }
        tx.instant();
    }

    fn close_dropdowns(&self) {
        self.store.update::<CalendarStoreState>(
            &self.scope,
            &self.key,
            CalendarStoreState::default,
            |st| {
                st.year_open = false;
                st.month_open = false;
            },
        );
    }

    fn toggle_dropdown(&self, kind: DropdownKind, focus_key: &str) {
        let mut opened = false;
        self.store.update::<CalendarStoreState>(
            &self.scope,
            &self.key,
            CalendarStoreState::default,
            |st| match kind {
                DropdownKind::Year => {
                    st.year_open = !st.year_open;
                    st.month_open = false;
                    opened = st.year_open;
                }
                DropdownKind::Month => {
                    st.month_open = !st.month_open;
                    st.year_open = false;
                    opened = st.month_open;
                }
            },
        );
        if opened {
            self.store.update::<MenuFocusState>(
                &self.scope,
                focus_key,
                MenuFocusState::default,
                MenuFocusState::reset,
            );
        } else {
            let _ = self.store.remove_silent::<MenuFocusState>(&self.scope, focus_key);
        }
    }

    fn open_dropdown_keyboard(&self, kind: DropdownKind, focus_key: &str, active_id: String) {
        self.store.update::<CalendarStoreState>(
            &self.scope,
            &self.key,
            CalendarStoreState::default,
            |st| match kind {
                DropdownKind::Year => {
                    st.year_open = true;
                    st.month_open = false;
                }
                DropdownKind::Month => {
                    st.month_open = true;
                    st.year_open = false;
                }
            },
        );
        self.store.update::<MenuFocusState>(
            &self.scope,
            focus_key,
            MenuFocusState::default,
            |f| {
                f.reset();
                f.kb_active_id = Some(active_id);
            },
        );
    }
}

/// Element Plus `2.14.10` `Calendar` builder (`<el-calendar>`).
pub struct Calendar {
    key: Option<String>,
    model_value: Option<CalendarDate>,
    default_value: Option<CalendarDate>,
    range: Option<(CalendarDate, CalendarDate)>,
    controller_type: CalendarControllerType,
    formatter: Option<CalendarFormatterFn>,
    header: Option<CalendarHeaderFn>,
    date_cell: Option<CalendarCellFn>,
    cell_height: f32,
    today: Option<CalendarDate>,
    on_change: Option<CalendarChangeFn>,
    parts: PartModifiers<CalendarPart>,
}

impl Default for Calendar {
    fn default() -> Self {
        Self::new()
    }
}

impl Calendar {
    /// Creates an uncontrolled `Calendar` with default button controller.
    pub fn new() -> Self {
        Self {
            key: None,
            model_value: None,
            default_value: None,
            range: None,
            controller_type: CalendarControllerType::Button,
            formatter: None,
            header: None,
            date_cell: None,
            cell_height: CALENDAR_CELL_HEIGHT,
            today: None,
            on_change: None,
            parts: PartModifiers::new(),
        }
    }

    /// Sets the stable element key used for focus, layout, and `WidgetStore` isolation.
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Sets the controlled selected date (`modelValue`).
    pub fn model_value(mut self, date: CalendarDate) -> Self {
        self.model_value = Some(date);
        self
    }

    /// Sets an optional controlled selected date.
    pub fn model_value_opt(mut self, date: Option<CalendarDate>) -> Self {
        self.model_value = date;
        self
    }

    /// Sets the initial selected date when uncontrolled.
    pub fn default_value(mut self, date: CalendarDate) -> Self {
        self.default_value = Some(date);
        self
    }

    /// Displays a bounded date range (at most two consecutive months), matching Element Plus `range`.
    pub fn range(mut self, start: CalendarDate, end: CalendarDate) -> Self {
        self.range = Some((start, end));
        self
    }

    /// Sets an optional bounded date range.
    pub fn range_opt(mut self, range: Option<(CalendarDate, CalendarDate)>) -> Self {
        self.range = range;
        self
    }

    /// Selects the header controller style (`Button` default or `Select`).
    pub fn controller_type(mut self, ty: CalendarControllerType) -> Self {
        self.controller_type = ty;
        self
    }

    /// Customizes dropdown option labels when `controller_type` is [`CalendarControllerType::Select`].
    pub fn formatter(mut self, f: CalendarFormatterFn) -> Self {
        self.formatter = Some(f);
        self
    }

    /// Replaces the default header content with a custom `#header` slot renderer.
    pub fn header(mut self, f: CalendarHeaderFn) -> Self {
        self.header = Some(f);
        self
    }

    /// Replaces the default day number rendering inside each cell with a `#date-cell` renderer.
    pub fn date_cell(mut self, f: CalendarCellFn) -> Self {
        self.date_cell = Some(f);
        self
    }

    /// Overrides the day cell height in logical pixels (default `85.0`).
    pub fn cell_height(mut self, height: f32) -> Self {
        self.cell_height = height.max(24.0);
        self
    }

    /// Overrides "today" for deterministic previews and unit tests.
    pub fn today(mut self, date: CalendarDate) -> Self {
        self.today = Some(date);
        self
    }

    /// Registers a state-erased change handler invoked when a date is selected or navigated.
    pub fn on_change(mut self, f: CalendarChangeFn) -> Self {
        self.on_change = Some(f);
        self
    }

    /// Registers a typed state mutation handler invoked when a date is selected or navigated.
    pub fn on_change_typed<S: 'static>(
        mut self,
        f: impl Fn(&mut S, CalendarDate, &mut Tx) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(move |s, date, tx| {
            f(s.downcast::<S>(), date, tx);
        }));
        self
    }

    /// Applies a [`PartModifiers`] customization hook to `part`.
    pub fn part(mut self, part: CalendarPart, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f);
        self
    }

    /// Applies a [`PartModifiers`] customization hook to the root container.
    pub fn map_root(mut self, f: impl Fn(El, &ElTheme) -> El + 'static) -> Self {
        self.parts.push_root(f);
        self
    }

    /// Builds the `Calendar` element using the unified `&UiCtx` protocol.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let dp = &cx.locale().datepicker;
        let fdow = dp.first_day_of_week % 7;
        let key = self.key.unwrap_or_else(|| DEFAULT_CALENDAR_KEY.to_owned());
        let scope = cx.scope().to_owned();
        let store = cx.store().clone();
        let today = self.today.unwrap_or_else(CalendarDate::today);
        let controlled = self.model_value.is_some();

        let store_state = store
            .get::<CalendarStoreState>(&scope, &key)
            .unwrap_or_default();

        let validated_range = self
            .range
            .map(|(start, end)| compute_validated_range(start, end, fdow))
            .unwrap_or_default();
        let in_range = !validated_range.is_empty();

        let selected_day = if controlled {
            self.model_value
        } else {
            store_state.selected_day.or(self.default_value)
        };
        let display_date = self
            .model_value
            .or(selected_day)
            .or_else(|| validated_range.first().map(|r| r.0))
            .unwrap_or(today);

        let rt = CalendarRuntime {
            store: store.clone(),
            scope,
            key: key.clone(),
            controlled,
            on_change: self.on_change,
        };

        let header_title = format_calendar_header(dp, display_date.year, display_date.month);
        let select_date_cb: Rc<dyn Fn(StateAccess<'_>, CalendarDateType, &mut Tx)> = {
            let rt_nav = rt.clone();
            Rc::new(move |s, action, tx| {
                let target = action.resolve(display_date, today);
                if target != display_date {
                    rt_nav.pick_date(s, target, true, tx);
                } else {
                    rt_nav.close_dropdowns();
                    tx.instant();
                }
            })
        };

        let header_content = if let Some(ref custom_header) = self.header {
            let hctx = CalendarHeaderCtx {
                date: header_title.clone(),
                current_date: display_date,
                selected_day,
                in_range,
                select_date: Rc::clone(&select_date_cb),
            };
            custom_header(&hctx, cx)
        } else {
            let title_el = self.parts.apply_part(
                CalendarPart::Title,
                text(header_title.clone())
                    .key(format!("{key}/title"))
                    .font(theme.font_base())
                    .color(theme.text_color_primary)
                    .truncate()
                    .shrink_by(0.0)
                    .clip_x(),
                theme,
            );

            let mut hdr_row = row()
                .w_full()
                .min_w(0.0)
                .flex_wrap()
                .justify_between()
                .center_y()
                .gap(8.0)
                .child(title_el);

            if !in_range {
                let ctrl_el = match self.controller_type {
                    CalendarControllerType::Button => {
                        build_button_controller(&key, dp, &select_date_cb, cx)
                    }
                    CalendarControllerType::Select => build_select_controller(
                        &rt,
                        display_date,
                        today,
                        store_state.year_open,
                        store_state.month_open,
                        self.formatter.as_ref(),
                        dp,
                        theme,
                        cx,
                    ),
                };
                let ctrl_el = self.parts.apply_part(CalendarPart::Controller, ctrl_el, theme);
                hdr_row = hdr_row.child(ctrl_el);
            }
            hdr_row
        };

        let border_color = theme.border_color_lighter;
        let header = self.parts.apply_part(
            CalendarPart::Header,
            row()
                .key(format!("{key}/header"))
                .w_full()
                .min_w(0.0)
                .py(CALENDAR_HEADER_PAD_Y)
                .px(CALENDAR_HEADER_PAD_X)
                .border_sides([0.0, 0.0, 1.0, 0.0], border_color)
                .center_y()
                .justify_between()
                .child(header_content),
            theme,
        );

        let mut body = col()
            .key(format!("{key}/body"))
            .w_full()
            .min_w(0.0)
            .pt(CALENDAR_BODY_PAD_TOP)
            .px(CALENDAR_BODY_PAD_X)
            .pb(CALENDAR_BODY_PAD_BOTTOM);

        if in_range {
            for (chunk_idx, &(chunk_start, chunk_end)) in validated_range.iter().enumerate() {
                let rows = build_range_rows(chunk_start, chunk_end);
                let table_el = build_date_table(
                    &format!("{key}/table-{chunk_idx}"),
                    &rows,
                    selected_day,
                    today,
                    true,
                    chunk_idx != 0,
                    self.cell_height,
                    self.date_cell.as_ref(),
                    &rt,
                    &self.parts,
                    dp,
                    theme,
                    cx,
                );
                body = body.child(table_el);
            }
        } else {
            let rows = build_month_rows(display_date.year, display_date.month, fdow);
            let table_el = build_date_table(
                &format!("{key}/table"),
                &rows,
                selected_day,
                today,
                false,
                false,
                self.cell_height,
                self.date_cell.as_ref(),
                &rt,
                &self.parts,
                dp,
                theme,
                cx,
            );
            body = body.child(table_el);
        }

        let body = self.parts.apply_part(CalendarPart::Body, body, theme);
        let root = col()
            .key(key)
            .w_full()
            .min_w(0.0)
            .fill(theme.fill_color_blank)
            .child(header)
            .child(body);
        let root = self.parts.apply_part(CalendarPart::Root, root, theme);
        self.parts.apply_root(root, theme)
    }
}

fn build_button_controller(
    key: &str,
    dp: &DatepickerLocale,
    select_date_cb: &Rc<dyn Fn(StateAccess<'_>, CalendarDateType, &mut Tx)>,
    cx: &UiCtx,
) -> El {
    let make_btn = |id: &str, action: CalendarDateType| {
        let cb = Rc::clone(select_date_cb);
        Button::new(action.label(dp))
            .key(format!("{key}/{id}"))
            .size(ComponentSize::Small)
            .on_press_handler(TxHandler::from_erased(move |s, tx| cb(s, action, tx)))
    };

    row().key(format!("{key}/button-group")).child(
        ButtonGroup::new()
            .key(format!("{key}/btn-grp"))
            .size(ComponentSize::Small)
            .button(make_btn("prev-month", CalendarDateType::PrevMonth))
            .button(make_btn("today", CalendarDateType::Today))
            .button(make_btn("next-month", CalendarDateType::NextMonth))
            .build(cx),
    )
}

#[allow(clippy::too_many_arguments)]
fn build_select_controller(
    rt: &CalendarRuntime,
    display_date: CalendarDate,
    today: CalendarDate,
    year_open: bool,
    month_open: bool,
    formatter: Option<&CalendarFormatterFn>,
    dp: &DatepickerLocale,
    theme: &ElTheme,
    cx: &UiCtx,
) -> El {
    let year_items: Vec<SelectNavItem> = (-10_i32..10_i32)
        .filter_map(|offset| {
            let y = display_date.year + offset;
            if y <= 0 {
                return None;
            }
            let lbl = match formatter {
                Some(f) => f(y, CalendarFormatterType::Year),
                None => dp.format_year(y),
            };
            Some(SelectNavItem {
                id: format!("year-{y}"),
                value: y,
                label: lbl,
            })
        })
        .collect();

    let month_items: Vec<SelectNavItem> = (1_i32..=12_i32)
        .map(|m| {
            let lbl = match formatter {
                Some(f) => f(m, CalendarFormatterType::Month),
                None => dp.short_month(m as u8).to_owned(),
            };
            SelectNavItem {
                id: format!("month-{m}"),
                value: m,
                label: lbl,
            }
        })
        .collect();

    let cur_year_label = year_items
        .iter()
        .find(|it| it.value == display_date.year)
        .map(|it| it.label.clone())
        .unwrap_or_else(|| dp.format_year(display_date.year));
    let cur_month_label = month_items
        .iter()
        .find(|it| it.value == display_date.month as i32)
        .map(|it| it.label.clone())
        .unwrap_or_else(|| dp.short_month(display_date.month).to_owned());

    let year_select = build_select_dropdown(
        rt,
        DropdownKind::Year,
        display_date.year,
        &cur_year_label,
        &year_items,
        year_open,
        CALENDAR_SELECT_YEAR_WIDTH,
        display_date,
        theme,
        cx,
    );
    let month_select = build_select_dropdown(
        rt,
        DropdownKind::Month,
        display_date.month as i32,
        &cur_month_label,
        &month_items,
        month_open,
        CALENDAR_SELECT_MONTH_WIDTH,
        display_date,
        theme,
        cx,
    );

    let rt_today = rt.clone();
    let today_btn = Button::new(dp.today.clone())
        .key(format!("{}/today", rt.key))
        .size(ComponentSize::Small)
        .on_press_handler(TxHandler::from_erased(move |s, tx| {
            if today != display_date {
                rt_today.pick_date(s, today, true, tx);
            } else {
                rt_today.close_dropdowns();
                tx.instant();
            }
        }))
        .build(cx);

    row()
        .key(format!("{}/select-controller", rt.key))
        .flex_wrap()
        .center_y()
        .gap(CALENDAR_SELECT_GAP)
        .child(year_select)
        .child(month_select)
        .child(today_btn)
}

fn apply_select_dropdown_choice(
    rt: &CalendarRuntime,
    kind: DropdownKind,
    display_date: CalendarDate,
    s: StateAccess<'_>,
    val: i32,
    tx: &mut Tx,
) {
    let next_date = match kind {
        DropdownKind::Year => CalendarDate::new(val, display_date.month, 1),
        DropdownKind::Month => CalendarDate::new(display_date.year, val as u8, 1),
    };
    rt.pick_date(s, next_date, true, tx);
}

#[allow(clippy::too_many_arguments)]
fn build_select_dropdown(
    rt: &CalendarRuntime,
    kind: DropdownKind,
    current_value: i32,
    current_label: &str,
    items: &[SelectNavItem],
    is_open: bool,
    width: f32,
    display_date: CalendarDate,
    theme: &ElTheme,
    cx: &UiCtx,
) -> El {
    let suffix = match kind {
        DropdownKind::Year => "year",
        DropdownKind::Month => "month",
    };
    let trigger_key = format!("{}/select-{suffix}", rt.key);
    let popup_key = format!("{}/select-{suffix}-popup", rt.key);
    let focus_key = format!("{}/select-{suffix}-focus", rt.key);
    let selected_id = format!("{suffix}-{current_value}");
    let chevron = if is_open { &ARROW_UP } else { &ARROW_DOWN };

    let content = row()
        .w_full()
        .min_w(0.0)
        .center_y()
        .justify_between()
        .gap(4.0)
        .child(
            text(current_label.to_owned())
                .font(theme.font_tabular(theme.font_size_extra_small))
                .color(theme.components.input_text_color)
                .truncate()
                .shrink_by(0.0)
                .clip_x(),
        )
        .child(
            ElIcon::new(chevron)
                .size(12.0)
                .color(theme.text_color_placeholder)
                .build(cx),
        );

    let mut trigger = FieldChrome::new(&trigger_key)
        .variant(Variant::Outlined)
        .size(ComponentSize::Small)
        .focused_opt(is_open.then_some(true))
        .track_focus_within(false)
        .width(width)
        .padding_x(7.0)
        .shell(content, cx)
        .key(trigger_key.clone())
        .role("combobox")
        .label(current_label.to_owned())
        .has_popup(HasPopup::Listbox)
        .expanded(is_open)
        .cursor(Cursor::Pointer)
        .focusable(true)
        .keyboard_focus_only();

    {
        let rt_press = rt.clone();
        let fk_press = focus_key.clone();
        trigger = trigger.on_press(TxHandler::from_erased(move |_, tx| {
            rt_press.toggle_dropdown(kind, &fk_press);
            tx.instant();
        }));
    }
    {
        let rt_kb = rt.clone();
        let fk_kb = focus_key.clone();
        let sel_id = selected_id.clone();
        trigger = trigger.on_key_handler(KeyHandler::from_erased(move |_, ev: &KeyEvent, tx| {
            if ev.mods.ctrl || ev.mods.cmd || ev.mods.alt || ev.mods.logo {
                return false;
            }
            match &ev.key {
                Key::Escape if is_open => {
                    rt_kb.close_dropdowns();
                    tx.instant();
                    true
                }
                Key::Enter | Key::Down | Key::Up if !is_open => {
                    rt_kb.open_dropdown_keyboard(kind, &fk_kb, sel_id.clone());
                    tx.instant();
                    true
                }
                Key::Text(t) if t == " " && !is_open => {
                    rt_kb.open_dropdown_keyboard(kind, &fk_kb, sel_id.clone());
                    tx.instant();
                    true
                }
                _ => false,
            }
        }));
    }

    let trigger = PopperFrame::attach_trigger_width_observer(trigger, cx, &trigger_key, is_open);

    if is_open {
        let focus_state = rt
            .store
            .get::<MenuFocusState>(&rt.scope, &focus_key)
            .unwrap_or_default();
        let is_kb_mode = focus_state.is_keyboard_mode();
        let nav_items = items.to_vec();

        let mut rows: Vec<El> = Vec::with_capacity(nav_items.len());
        for item in &nav_items {
            let val = item.value;
            let selected = val == current_value;
            let active = focus_state.is_row_active(0, &item.id);
            let pal = MenuRowPalette::option(theme, selected, false);

            let mut row_children = vec![
                text(item.label.clone())
                    .font(theme.font_tabular(theme.font_size_extra_small))
                    .color(pal.resolved_fg(active))
                    .truncate()
                    .shrink_by(0.0)
                    .clip_x(),
            ];
            if selected {
                row_children.push(
                    ElIcon::new(&CHECK)
                        .size(12.0)
                        .color(theme.primary.base)
                        .build(cx),
                );
            }

            let mut row_el = MenuRow::new(format!("{popup_key}/opt-{val}"), pal)
                .role("option")
                .label(item.label.clone())
                .height(CALENDAR_SELECT_ROW_H)
                .px(10.0)
                .radius(0.0)
                .justify_between(true)
                .clip_x(true)
                .active(active)
                .suppress_hover(is_kb_mode)
                .a11y_selected(selected)
                .focusable(false)
                .focus_ring_width(0.0)
                .preserve_focus_on_press(true)
                .children(row_children)
                .build(theme);

            let st_h = rt.store.clone();
            let sc_h = rt.scope.clone();
            let fk_h = focus_key.clone();
            let id_h = item.id.clone();
            row_el = row_el.on_hover_change_handler(BoolHandler::from_erased(move |_, inside, tx| {
                if inside {
                    let mut need_commit = false;
                    st_h.update_in_place_silent(&sc_h, &fk_h, MenuFocusState::default, |f| {
                        need_commit = f.on_row_hover_enter(0, &id_h, false, false).0;
                    });
                    if need_commit {
                        st_h.update(&sc_h, &fk_h, MenuFocusState::default, |_| {});
                        tx.instant();
                    } else {
                        tx.live_only();
                    }
                } else {
                    st_h.update_in_place_silent(&sc_h, &fk_h, MenuFocusState::default, |f| {
                        f.on_row_hover_leave(&id_h);
                    });
                    tx.live_only();
                }
            }));

            let rt_sel = rt.clone();
            row_el = row_el.on_press(TxHandler::from_erased(move |s, tx| {
                apply_select_dropdown_choice(&rt_sel, kind, display_date, s, val, tx);
            }));
            rows.push(row_el);
        }

        let close_handler = {
            let rt_c = rt.clone();
            TxHandler::from_erased(move |_, tx| {
                rt_c.close_dropdowns();
                tx.instant();
            })
        };

        let list = el()
            .key(format!("{popup_key}/scroll"))
            .w_full()
            .max_h(CALENDAR_SELECT_POPUP_MAX_H - 4.0)
            .min_h(0.0)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .child(col().w_full().py(4.0).children(rows));

        let mut card = PopperFrame::new(popup_key.clone(), trigger_key.clone())
            .placement(Placement::BottomStart)
            .gap(4.0)
            .width_mode(PopupWidthMode::MatchTrigger)
            .fallback_width(width)
            .max_height(CALENDAR_SELECT_POPUP_MAX_H)
            .padding(0.0)
            .child_gap(0.0)
            .role("listbox")
            .label(current_label.to_owned())
            .instant_hover(true)
            .swallow_press(true)
            .preserve_focus_on_press(true)
            .focus_return(trigger_key.clone())
            .on_close(close_handler.clone())
            .child(list)
            .build(cx);

        let rt_k = rt.clone();
        let fk_k = focus_key.clone();
        card = card.key_layer_handler(KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
            let mut outcome = MenuKeyOutcome::Ignored;
            rt_k.store.update_in_place_silent(
                &rt_k.scope,
                &fk_k,
                MenuFocusState::default,
                |f| {
                    outcome = handle_menu_key(ev, &nav_items, f);
                },
            );
            match outcome {
                MenuKeyOutcome::Handled => {
                    rt_k.store
                        .update(&rt_k.scope, &fk_k, MenuFocusState::default, |_| {});
                    tx.instant();
                    true
                }
                MenuKeyOutcome::Close { .. } => {
                    rt_k.close_dropdowns();
                    tx.instant();
                    true
                }
                MenuKeyOutcome::Activate(id) => {
                    if let Some(found) = nav_items.iter().find(|it| it.id == id) {
                        apply_select_dropdown_choice(&rt_k, kind, display_date, s, found.value, tx);
                        return true;
                    }
                    false
                }
                MenuKeyOutcome::Ignored => false,
            }
        }));
        card = attach_menu_kb_pointer_exit(
            card,
            is_kb_mode,
            rt.store.clone(),
            rt.scope.clone(),
            focus_key,
            MenuFocusState::default,
            |f| f,
        );

        PopupDismiss::new(format!("{popup_key}-scrim"), close_handler)
            .protect_popup(&popup_key)
            .protect_trigger(&trigger_key)
            .push(cx);
        cx.push_popup(card);
    }

    trigger
}

#[allow(clippy::too_many_arguments)]
fn build_date_table(
    table_key: &str,
    rows: &[Vec<CalendarGridCell>],
    selected_day: Option<CalendarDate>,
    today: CalendarDate,
    is_range: bool,
    hide_header: bool,
    cell_height: f32,
    date_cell: Option<&CalendarCellFn>,
    rt: &CalendarRuntime,
    parts: &PartModifiers<CalendarPart>,
    dp: &DatepickerLocale,
    theme: &ElTheme,
    cx: &UiCtx,
) -> El {
    let border_color = theme.border_color_lighter;
    let mut table = col().key(table_key.to_owned()).role("grid").w_full().min_w(0.0);

    if !hide_header {
        let week_labels = dp.ordered_weeks();
        let mut head_row = row().key(format!("{table_key}/thead")).role("row").w_full().min_w(0.0);
        for (col_idx, &wlabel) in week_labels.iter().enumerate() {
            let th = parts.apply_part(
                CalendarPart::WeekdayHeader,
                row()
                    .key(format!("{table_key}/th-{col_idx}"))
                    .role("columnheader")
                    .w(0.0)
                    .grow(1.0)
                    .min_w(0.0)
                    .py(CALENDAR_TH_PAD_Y)
                    .center()
                    .child(
                        text(wlabel.to_owned())
                            .font(theme.font_base().lh((theme.font_size_base * 1.5).round()))
                            .color(theme.text_color_regular)
                            .truncate()
                            .shrink_by(0.0)
                            .clip_x(),
                    ),
                theme,
            );
            head_row = head_row.child(th);
        }
        table = table.child(head_row);
    }

    for (row_idx, week) in rows.iter().enumerate() {
        let mut tr = row()
            .key(format!("{table_key}/row-{row_idx}"))
            .role("row")
            .w_full()
            .min_w(0.0);
        for (col_idx, cell) in week.iter().enumerate() {
            let is_current = cell.cell_type == CalendarCellType::CurrentMonth;
            let is_selected = is_current && selected_day == Some(cell.date);
            let is_today = is_current && cell.date == today;
            let iso = cell.date.format_iso();

            let bg = if is_selected {
                theme.primary.light_9
            } else {
                Color::TRANSPARENT
            };
            let fg = if is_today {
                theme.primary.base
            } else if !is_range && !is_current {
                theme.text_color_placeholder
            } else {
                theme.text_color_primary
            };

            let cell_inner = if let Some(render_cell) = date_cell {
                let data = CalendarDateCellData {
                    is_selected: selected_day == Some(cell.date),
                    is_today: cell.date == today,
                    cell_type: cell.cell_type,
                    day: iso.clone(),
                    date: cell.date,
                };
                render_cell(&data, cx)
            } else {
                text(cell.date.day.to_string())
                    .font(
                        theme
                            .font_tabular(theme.font_size_base)
                            .lh((theme.font_size_base * 1.15).round()),
                    )
                    .color(fg)
            };

            let border_top = if row_idx == 0 && !hide_header { 1.0 } else { 0.0 };
            let border_left = if col_idx == 0 { 1.0 } else { 0.0 };
            let rt_cell = rt.clone();
            let picked = cell.date;

            let cell_el = col()
                .key(format!("{table_key}/cell-{iso}"))
                .role("gridcell")
                .label(iso)
                .a11y_selected(is_selected)
                .w(0.0)
                .grow(1.0)
                .min_w(0.0)
                .h(cell_height)
                .padding(CALENDAR_DAY_PAD)
                .items_start()
                .fill(bg)
                .hover_fill(theme.primary.light_9)
                .hover_motion(Anim::INSTANT, Anim::INSTANT)
                .border_sides([border_top, 1.0, 1.0, border_left], border_color)
                .cursor(Cursor::Pointer)
                .focusable(true)
                .keyboard_focus_only()
                .press_on_return()
                .focus_ring(1.0, -1.0, theme.primary.base)
                .on_press(TxHandler::from_erased(move |s, tx| {
                    rt_cell.pick_date(s, picked, true, tx);
                }))
                .child(cell_inner);

            tr = tr.child(parts.apply_part(CalendarPart::Cell, cell_el, theme));
        }
        table = table.child(tr);
    }

    parts.apply_part(CalendarPart::Table, table, theme)
}

/// Formats the calendar header matching Element Plus `calendar.vue` (`YYYY MMMM`).
fn format_calendar_header(dp: &DatepickerLocale, year: i32, month: u8) -> String {
    format!("{} {}", dp.format_year(year), dp.month_label(month))
}

/// Builds a 7-column month grid starting on `first_day_of_week` (`0 = Sun .. 6 = Sat`).
fn build_month_rows(year: i32, month: u8, first_day_of_week: u8) -> Vec<Vec<CalendarGridCell>> {
    let first = CalendarDate::new(year, month, 1);
    let fdow = (first_day_of_week % 7) as i32;
    let leading = (first.weekday() as i32 - fdow).rem_euclid(7) as usize;
    let days_in_month = CalendarDate::days_in_month(year, month) as usize;

    let mut cells = Vec::with_capacity(42);
    for i in (0..leading).rev() {
        cells.push(CalendarGridCell {
            date: first.add_days(-((i + 1) as i32)),
            cell_type: CalendarCellType::PrevMonth,
        });
    }
    for d in 1..=days_in_month {
        cells.push(CalendarGridCell {
            date: CalendarDate::new(year, month, d as u8),
            cell_type: CalendarCellType::CurrentMonth,
        });
    }
    let trailing = (7 - (cells.len() % 7)) % 7;
    let last = first.last_of_month();
    for i in 1..=trailing {
        cells.push(CalendarGridCell {
            date: last.add_days(i as i32),
            cell_type: CalendarCellType::NextMonth,
        });
    }

    cells.chunks(7).map(<[CalendarGridCell]>::to_vec).collect()
}

/// Builds 7-column range rows for a validated chunk `(start, end)`, padding trailing days as `NextMonth`.
fn build_range_rows(start: CalendarDate, end: CalendarDate) -> Vec<Vec<CalendarGridCell>> {
    let span = end.diff_days(start);
    if span < 0 {
        return Vec::new();
    }
    let count = (span + 1) as usize;
    let mut cells = Vec::with_capacity(count + 6);
    for i in 0..count {
        cells.push(CalendarGridCell {
            date: start.add_days(i as i32),
            cell_type: CalendarCellType::CurrentMonth,
        });
    }
    let trailing = (7 - (cells.len() % 7)) % 7;
    for i in 1..=trailing {
        cells.push(CalendarGridCell {
            date: end.add_days(i as i32),
            cell_type: CalendarCellType::NextMonth,
        });
    }
    cells.chunks(7).map(<[CalendarGridCell]>::to_vec).collect()
}

/// Computes Element Plus `use-calendar.ts`-equivalent month-split week chunks for `[start, end]`.
/// Returns an empty `Vec` when `start > end` or the span exceeds two months.
pub fn compute_validated_range(
    start: CalendarDate,
    end: CalendarDate,
    first_day_of_week: u8,
) -> Vec<(CalendarDate, CalendarDate)> {
    if start > end {
        return Vec::new();
    }
    let same_month = start.year == end.year && start.month == end.month;
    let next_m = start.add_months(1);
    let adjacent = next_m.year == end.year && next_m.month == end.month;
    if !same_month && !adjacent {
        return Vec::new();
    }

    let first_day = start.start_of_week_with(first_day_of_week);
    let last_day = end.end_of_week_with(first_day_of_week);
    let month_span = last_day.month_index() - first_day.month_index();

    let raw_chunks: Vec<(CalendarDate, CalendarDate)> = if month_span == 0 {
        vec![(first_day, last_day)]
    } else if month_span == 1 {
        let first_month_last = first_day.last_of_month();
        let last_month_first = last_day.first_of_month();
        let same_week = first_month_last.start_of_week_with(first_day_of_week)
            == last_month_first.start_of_week_with(first_day_of_week);
        let last_month_start = if same_week {
            last_month_first.add_days(7)
        } else {
            last_month_first
        };
        vec![
            (first_day, first_month_last),
            (last_month_start.start_of_week_with(first_day_of_week), last_day),
        ]
    } else if month_span == 2 {
        let first_month_last = first_day.last_of_month();
        let second_month_first = first_day.add_months(1).first_of_month();
        let same_week_1 = first_month_last.start_of_week_with(first_day_of_week)
            == second_month_first.start_of_week_with(first_day_of_week);
        let second_month_start = if same_week_1 {
            second_month_first.add_days(7)
        } else {
            second_month_first
        };
        let second_month_last = second_month_start.last_of_month();
        let last_month_first = last_day.first_of_month();
        let same_week_2 = second_month_last.start_of_week_with(first_day_of_week)
            == last_month_first.start_of_week_with(first_day_of_week);
        let last_month_start = if same_week_2 {
            last_month_first.add_days(7)
        } else {
            last_month_first
        };
        vec![
            (first_day, first_month_last),
            (
                second_month_start.start_of_week_with(first_day_of_week),
                second_month_last,
            ),
            (last_month_start.start_of_week_with(first_day_of_week), last_day),
        ]
    } else {
        return Vec::new();
    };

    raw_chunks.into_iter().filter(|(s, e)| s <= e).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ep_primitives::locale::ElLocale;
    use ep_primitives::testing::RuneTestHarness;
    use ep_tokens::theme::ThemeConfig;

    #[test]
    fn locale_switches_sunday_vs_monday_first_and_header_order() {
        let fixed = CalendarDate::new(2026, 9, 15); // Sep 1, 2026 is Tuesday.

        let h_en = RuneTestHarness::with_config(
            (),
            move |_, ui| {
                col().w_full().child(
                    Calendar::new()
                        .key("cal-en")
                        .default_value(fixed)
                        .today(fixed)
                        .build(ui),
                )
            },
            (840.0, 620.0),
            ThemeConfig::default(),
            ElLocale::en_us(),
        );
        h_en.assert_no_duplicate_keys();
        let en_els = h_en.elements();
        let en_title = en_els
            .iter()
            .find(|e| e.key.as_deref() == Some("cal-en/title"))
            .expect("en title");
        assert_eq!(en_title.text.as_deref(), Some("2026 September"));

        let en_rows = build_month_rows(2026, 9, 0);
        // Sun Aug 30, Mon Aug 31, Tue Sep 1
        assert_eq!(en_rows[0][0].date, CalendarDate::new(2026, 8, 30));
        assert_eq!(en_rows[0][0].cell_type, CalendarCellType::PrevMonth);
        assert_eq!(en_rows[0][2].date, CalendarDate::new(2026, 9, 1));
        assert_eq!(en_rows[0][2].cell_type, CalendarCellType::CurrentMonth);

        let h_zh = RuneTestHarness::with_config(
            (),
            move |_, ui| {
                col().w_full().child(
                    Calendar::new()
                        .key("cal-zh")
                        .default_value(fixed)
                        .today(fixed)
                        .build(ui),
                )
            },
            (840.0, 620.0),
            ThemeConfig::default(),
            ElLocale::zh_cn(),
        );
        h_zh.assert_no_duplicate_keys();
        let zh_els = h_zh.elements();
        let zh_title = zh_els
            .iter()
            .find(|e| e.key.as_deref() == Some("cal-zh/title"))
            .expect("zh title");
        assert_eq!(zh_title.text.as_deref(), Some("2026年 9 月"));

        let zh_rows = build_month_rows(2026, 9, 1);
        // Mon Aug 31, Tue Sep 1
        assert_eq!(zh_rows[0][0].date, CalendarDate::new(2026, 8, 31));
        assert_eq!(zh_rows[0][1].date, CalendarDate::new(2026, 9, 1));

        // Verify Sunday-first vs Monday-first header cells rendered cleanly.
        let en_th0 = en_els
            .iter()
            .find(|e| e.key.as_deref() == Some("cal-en/table/th-0"))
            .expect("en th-0");
        let zh_th0 = zh_els
            .iter()
            .find(|e| e.key.as_deref() == Some("cal-zh/table/th-0"))
            .expect("zh th-0");
        assert!(en_th0.rect[2] > 0.0 && zh_th0.rect[2] > 0.0);
        h_en.assert_no_sticky_mouse_focus();
        h_zh.assert_no_sticky_mouse_focus();
    }

    #[test]
    fn prev_today_next_navigation_and_day_pick_work_uncontrolled() {
        let today = CalendarDate::new(2026, 6, 15);
        let mut h = RuneTestHarness::new(
            (),
            move |_, ui| {
                col().w_full().child(
                    Calendar::new()
                        .key("cal-nav")
                        .default_value(today)
                        .today(today)
                        .build(ui),
                )
            },
            (840.0, 620.0),
        );

        let title_of = |harness: &RuneTestHarness<()>| -> String {
            harness
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("cal-nav/title"))
                .and_then(|e| e.text)
                .unwrap_or_default()
        };
        assert_eq!(title_of(&h), "2026 June");

        h.click_key("cal-nav/prev-month");
        assert_eq!(title_of(&h), "2026 May");

        h.click_key("cal-nav/next-month");
        assert_eq!(title_of(&h), "2026 June");

        h.click_key("cal-nav/next-month");
        assert_eq!(title_of(&h), "2026 July");

        h.click_key("cal-nav/today");
        assert_eq!(title_of(&h), "2026 June");

        // Clicking a leading prev-month cell switches month to May 2026.
        h.click_key("cal-nav/table/cell-2026-05-31");
        assert_eq!(title_of(&h), "2026 May");
        h.assert_no_sticky_mouse_focus();
        h.assert_no_duplicate_keys();
    }

    #[test]
    fn bounded_range_and_custom_date_cell_render_properly() {
        let start = CalendarDate::new(2019, 3, 4);
        let end = CalendarDate::new(2019, 3, 24);

        // en-US Sunday-first: 2019-03-03..2019-03-30 (single 4-week chunk).
        let en_chunks = compute_validated_range(start, end, 0);
        assert_eq!(
            en_chunks,
            vec![(CalendarDate::new(2019, 3, 3), CalendarDate::new(2019, 3, 30))]
        );
        // zh-CN Monday-first: 2019-03-04..2019-03-24 (single 3-week chunk).
        let zh_chunks = compute_validated_range(start, end, 1);
        assert_eq!(zh_chunks, vec![(start, end)]);
        // Invalid > 2 months returns empty.
        assert!(
            compute_validated_range(
                CalendarDate::new(2026, 1, 1),
                CalendarDate::new(2026, 4, 1),
                0
            )
            .is_empty()
        );
        // Cross-month valid range produces 2 chunks.
        let cross = compute_validated_range(
            CalendarDate::new(2026, 1, 25),
            CalendarDate::new(2026, 2, 15),
            0,
        );
        assert_eq!(cross.len(), 2);

        let mut h = RuneTestHarness::new(
            (),
            move |_, ui| {
                col().w_full().child(
                    Calendar::new()
                        .key("cal-range")
                        .range(start, end)
                        .today(CalendarDate::new(2019, 3, 12))
                        .date_cell(Rc::new(|data, inner_cx| {
                            let mark = if data.is_selected { "*" } else { "" };
                            text(format!("{}{mark}", data.date.day))
                                .key(format!("custom-{}", data.day))
                                .font(inner_cx.theme().font_tabular(12.0))
                                .color(inner_cx.theme().primary.base)
                        }))
                        .build(ui),
                )
            },
            (840.0, 560.0),
        );

        h.assert_no_duplicate_keys();
        let els = h.elements();
        // Header button group hidden in range mode.
        assert!(!els.iter().any(|e| e.key.as_deref() == Some("cal-range/button-group")));
        // Custom cell rendered inside chunk 0.
        assert!(els.iter().any(|e| e.key.as_deref() == Some("custom-2019-03-12")));
        h.click_key("cal-range/table-0/cell-2019-03-15");
        let picked = h
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("custom-2019-03-15"))
            .expect("custom selected cell");
        assert_eq!(picked.text.as_deref(), Some("15*"));
    }

    #[test]
    fn select_controller_custom_header_controlled_and_zero_fps_idle() {
        #[derive(Clone)]
        struct St {
            date: CalendarDate,
        }

        let initial = CalendarDate::new(2026, 4, 10);
        let mut h = RuneTestHarness::new(
            St { date: initial },
            move |st, ui| {
                col().w_full().gap(12.0).child(
                    Calendar::new()
                        .key("cal-sel")
                        .model_value(st.date)
                        .today(initial)
                        .controller_type(CalendarControllerType::Select)
                        .on_change_typed(|s: &mut St, d, _| s.date = d)
                        .build(ui),
                )
            },
            (840.0, 640.0),
        );

        h.assert_no_duplicate_keys();
        // Settle and verify 0-FPS idle.
        h.settle_all();
        assert!(!h.step(0.016), "settled calendar must remain 0-FPS idle");

        // Open month dropdown and pick June (6, clearly inside the 216px scroll viewport).
        h.click_key("cal-sel/select-month");
        assert!(h.find("cal-sel/select-month-popup/opt-6").is_some());
        h.click_key("cal-sel/select-month-popup/opt-6");
        assert_eq!(h.state().date, CalendarDate::new(2026, 6, 1));

        // Open year dropdown and pick 2019 (clearly inside the 216px scroll viewport).
        h.click_key("cal-sel/select-year");
        assert!(h.find("cal-sel/select-year-popup/opt-2019").is_some());
        h.click_key("cal-sel/select-year-popup/opt-2019");
        assert_eq!(h.state().date, CalendarDate::new(2019, 6, 1));

        // Click today button returns to controlled today.
        h.click_key("cal-sel/today");
        assert_eq!(h.state().date, initial);
        h.pump_until_idle(1.0 / 60.0, 60);
        assert!(
            !h.animating() && h.next_wake().is_none(),
            "calendar must return to 0-FPS idle after select close (reasons={:?}, next_wake={:?})",
            h.runtime().animating_reasons(),
            h.next_wake()
        );
        h.assert_no_duplicate_keys();

        // Custom header slot dispatches PrevYear / NextYear through CalendarHeaderCtx.
        let mut h_hdr = RuneTestHarness::new(
            St { date: initial },
            move |st, ui| {
                col().w_full().child(
                    Calendar::new()
                        .key("cal-hdr")
                        .model_value(st.date)
                        .today(initial)
                        .header(Rc::new(|hctx, inner_cx| {
                            row()
                                .w_full()
                                .justify_between()
                                .center_y()
                                .child(text(hctx.date.clone()).key("hdr-date"))
                                .child(
                                    Button::new("Next Year")
                                        .key("hdr-next-year")
                                        .size(ComponentSize::Small)
                                        .on_press_handler(
                                            hctx.select_date_handler(CalendarDateType::NextYear),
                                        )
                                        .build(inner_cx),
                                )
                        }))
                        .on_change_typed(|s: &mut St, d, _| s.date = d)
                        .build(ui),
                )
            },
            (840.0, 620.0),
        );
        h_hdr.click_key("hdr-next-year");
        assert_eq!(h_hdr.state().date, CalendarDate::new(2027, 4, 1));
        h_hdr.assert_no_sticky_mouse_focus();
    }
}
