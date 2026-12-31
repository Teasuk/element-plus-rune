//! Passive non-modal outside-press dismissal primitive (`PopupDismiss`) built on Rune's
//! window-wide passive `El::on_any_press_handler` and first-frame `El::drawn_rect_into` probes.
//!
//! Unlike a full-window active `scrim_handler` (`.on_press(...)`), `PopupDismiss` mounts a
//! non-hit-taking passive observer (`takes_pointer == false`) plus zero-area `.inert()` anchor
//! probes tracking each protected popup/submenu/trigger bounding box. Underlying UI (such as
//! sidebar navigation items, scroll containers, and buttons) retains full hover feedback, cursor
//! styling, wheel scrolling, and single-click pass-through activation while the popup is open.

use rune::{
    Align, Anim, AnyPressHandler, El, Live, PointerButton, Side, Transition, TxHandler, el,
};

use crate::context::UiCtx;

const HIT_PAD_PT: f32 = 0.5;

#[derive(Clone)]
struct ProtectedSlot {
    target_key: String,
    primary_only: bool,
    tl: Live<[f32; 4]>,
    br: Live<[f32; 4]>,
}

impl ProtectedSlot {
    fn new(target_key: String, primary_only: bool) -> Self {
        Self {
            target_key,
            primary_only,
            tl: Live::new([f32::NAN; 4]),
            br: Live::new([f32::NAN; 4]),
        }
    }

    #[inline]
    fn contains(&self, wx: f32, wy: f32) -> bool {
        let tl = self.tl.get();
        let br = self.br.get();
        if !(tl[0].is_finite() && tl[1].is_finite() && br[0].is_finite() && br[1].is_finite()) {
            return false;
        }
        let w = br[0] - tl[0];
        let h = br[1] - tl[1];
        if w <= 0.5 || h <= 0.5 {
            return false;
        }
        let x0 = tl[0].min(br[0]) - HIT_PAD_PT;
        let y0 = tl[1].min(br[1]) - HIT_PAD_PT;
        let x1 = tl[0].max(br[0]) + HIT_PAD_PT;
        let y1 = tl[1].max(br[1]) + HIT_PAD_PT;
        wx >= x0 && wx <= x1 && wy >= y0 && wy <= y1
    }
}

#[derive(Clone, Default)]
struct PopupDismissCache {
    slots: Vec<ProtectedSlot>,
}

/// Non-modal outside-press dismissal builder that closes an open floating surface without
/// isolating hover, cursor, scroll, or first-click actions on background elements.
pub struct PopupDismiss {
    key: String,
    on_close: TxHandler,
    specs: Vec<(String, bool)>,
}

impl PopupDismiss {
    /// Creates a passive outside-press observer keyed by `key` (conventionally `"{widget}/scrim"`).
    pub fn new(key: impl Into<String>, on_close: TxHandler) -> Self {
        Self {
            key: key.into(),
            on_close,
            specs: Vec::new(),
        }
    }

    /// Marks `popup_key` (popup card or submenu card) as inside-bounds for all mouse buttons.
    pub fn protect_popup(mut self, popup_key: impl Into<String>) -> Self {
        let k = popup_key.into();
        if !k.is_empty() {
            self.specs.push((k, false));
        }
        self
    }

    /// Marks multiple popup or submenu keys as inside-bounds for all mouse buttons.
    pub fn protect_popups<I, S>(mut self, keys: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        for k in keys {
            self = self.protect_popup(k);
        }
        self
    }

    /// Marks `trigger_key` as protected against primary-button dismissal so the trigger's own
    /// click handler can toggle the popup closed without double-toggling.
    pub fn protect_trigger(mut self, trigger_key: impl Into<String>) -> Self {
        let k = trigger_key.into();
        if !k.is_empty() {
            self.specs.push((k, true));
        }
        self
    }

    /// Conditionally marks an optional `trigger_key` as protected against primary-button dismissal.
    pub fn protect_trigger_opt(self, trigger_key: Option<String>) -> Self {
        if let Some(k) = trigger_key {
            self.protect_trigger(k)
        } else {
            self
        }
    }

    /// Builds `(observer_el, probe_els)` while reusing cached [`Live`] handles across open frames.
    pub fn build_with_probes(self, cx: &UiCtx) -> (El, Vec<El>) {
        let cache_key = format!("__popup_dismiss:{}", self.key);
        let specs = self.specs;
        let mut resolved_slots = Vec::with_capacity(specs.len());
        cx.store().update(
            cx.scope(),
            &cache_key,
            PopupDismissCache::default,
            |cache| {
                let mut next_slots = Vec::with_capacity(specs.len());
                for (target_key, primary_only) in &specs {
                    if let Some(existing) = cache.slots.iter().find(|s| {
                        s.target_key == *target_key && s.primary_only == *primary_only
                    }) {
                        next_slots.push(existing.clone());
                    } else {
                        next_slots.push(ProtectedSlot::new(target_key.clone(), *primary_only));
                    }
                }
                cache.slots = next_slots.clone();
                resolved_slots = next_slots;
            },
        );

        let mut probes = Vec::with_capacity(resolved_slots.len() * 2);
        for (idx, slot) in resolved_slots.iter().enumerate() {
            let probe_tl = el()
                .key(format!("{}/p{idx}-tl", self.key))
                .role("none")
                .w(0.0)
                .h(0.0)
                .inert()
                .a11y_hidden()
                .frame_motion(Anim::INSTANT)
                .transition(Transition::none())
                .instant_changes()
                .anchored(slot.target_key.clone(), Side::Top, Align::Start, 0.0)
                .anchored_margin(0.0)
                .drawn_rect_into(&slot.tl);
            let probe_br = el()
                .key(format!("{}/p{idx}-br", self.key))
                .role("none")
                .w(0.0)
                .h(0.0)
                .inert()
                .a11y_hidden()
                .frame_motion(Anim::INSTANT)
                .transition(Transition::none())
                .instant_changes()
                .anchored(slot.target_key.clone(), Side::Bottom, Align::End, 0.0)
                .anchored_margin(0.0)
                .drawn_rect_into(&slot.br);
            probes.push(probe_tl);
            probes.push(probe_br);
        }

        let close_h = self.on_close;
        let observer = el()
            .key(self.key)
            .role("none")
            .absolute(0.0, 0.0)
            .w(1.0)
            .h(1.0)
            .a11y_hidden()
            .frame_motion(Anim::INSTANT)
            .transition(Transition::none())
            .instant_changes()
            .on_any_press_handler(AnyPressHandler::from_erased(move |s, btn, ev, tx| {
                let wx = ev.window_x;
                let wy = ev.window_y;
                let inside_protected = resolved_slots.iter().any(|slot| {
                    if slot.primary_only && btn != PointerButton::Primary {
                        return false;
                    }
                    slot.contains(wx, wy)
                });
                if inside_protected {
                    tx.live_only();
                } else {
                    close_h.call(s, tx);
                }
            }));

        (observer, probes)
    }

    /// Pushes the passive observer and its bounds probes directly into `cx.push_popup(...)`.
    pub fn push(self, cx: &UiCtx) {
        let (observer, probes) = self.build_with_probes(cx);
        cx.push_popup(observer);
        for p in probes {
            cx.push_popup(p);
        }
    }

    /// Maps the passive observer element (for `PartModifiers`) before pushing the observer and
    /// its bounds probes into `cx.push_popup(...)`.
    pub fn push_mapped(self, cx: &UiCtx, map_observer: impl FnOnce(El) -> El) {
        let (observer, probes) = self.build_with_probes(cx);
        cx.push_popup(map_observer(observer));
        for p in probes {
            cx.push_popup(p);
        }
    }

    /// Returns whether window coordinates `(wx, wy)` lie inside `rect` (`[x, y, w, h]`).
    #[inline]
    pub fn rect_contains(rect: [f32; 4], wx: f32, wy: f32) -> bool {
        rect[2] > 0.0
            && rect[3] > 0.0
            && wx >= rect[0]
            && wx <= rect[0] + rect[2]
            && wy >= rect[1]
            && wy <= rect[1] + rect[3]
    }

    /// Attaches a passive outside-press handler onto `popup_el` that invokes `on_close` when a
    /// press lands outside both `popup_el` and the optional window-space `protected_rect` (such as
    /// a combobox input or range-picker trigger).
    pub fn attach_outside_press<F>(popup_el: El, protected_rect: F, on_close: TxHandler) -> El
    where
        F: Fn() -> Option<[f32; 4]> + 'static,
    {
        popup_el.on_any_press_handler(AnyPressHandler::from_erased(move |s, _btn, ev, tx| {
            let in_popup = ev.x >= 0.0 && ev.y >= 0.0 && ev.x <= ev.w && ev.y <= ev.h;
            let in_protected =
                protected_rect().is_some_and(|r| Self::rect_contains(r, ev.window_x, ev.window_y));
            if !in_popup && !in_protected {
                on_close.call(s, tx);
            } else {
                tx.live_only();
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use rune::{Color, Cursor, Cx, Env, Runtime, col, el, row, text};

    use super::*;
    use crate::app_root::{ElApp, configure_cx};
    use crate::host::HeadlessHost;
    use crate::store::WidgetStore;
    use ep_tokens::{ConfigProvider, ElLocale};

    #[derive(Default)]
    struct DismissState {
        open: bool,
        nav_clicks: usize,
        inside_clicks: usize,
        store: WidgetStore,
    }

    fn view(s: &DismissState, cx: &mut Cx<DismissState>) -> El {
        let mut theme = ConfigProvider::new().resolve();
        theme.motion = false;
        configure_cx(cx, &theme);
        let ui_cx = UiCtx::new(
            theme.clone(),
            ElLocale::en_us(),
            s.store.clone(),
            Rc::new(HeadlessHost::new()),
        );

        let nav_btn = el()
            .key("left-nav-btn")
            .role("button")
            .w(120.0)
            .h(36.0)
            .fill(theme.bg_color)
            .hover_fill(theme.primary.light_9)
            .cursor(Cursor::Pointer)
            .on_press(|st: &mut DismissState| st.nav_clicks += 1)
            .child(text("Sidebar Nav"));

        let trig_btn = el()
            .key("pop/trigger")
            .role("button")
            .w(100.0)
            .h(32.0)
            .cursor(Cursor::Pointer)
            .on_press(|st: &mut DismissState| st.open = !st.open)
            .child(text("Toggle Pop"));

        if s.open {
            PopupDismiss::new(
                "pop/scrim",
                TxHandler::new(|st: &mut DismissState, _| st.open = false),
            )
            .protect_popup("pop/card")
            .protect_trigger("pop/trigger")
            .push(&ui_cx);

            let card = col()
                .key("pop/card")
                .w(160.0)
                .h(80.0)
                .fill(Color::WHITE)
                .frame_motion(Anim::INSTANT)
                .transition(Transition::none())
                .instant_changes()
                .anchored_fit("pop/trigger", Side::Bottom, Align::Start, 6.0)
                .child(
                    el().key("pop/inside-btn")
                        .role("button")
                        .w(100.0)
                        .h(28.0)
                        .cursor(Cursor::Pointer)
                        .on_press(|st: &mut DismissState| st.inside_clicks += 1),
                );
            ui_cx.push_popup(card);
        }

        ElApp::new(row().padding(24.0).gap(40.0).child(nav_btn).child(trig_btn)).build(&ui_cx)
    }

    #[test]
    fn passive_dismiss_preserves_hover_cursor_and_single_click_passthrough() {
        let mut rt = Runtime::new(
            DismissState::default(),
            view,
            (640.0, 400.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.016);

        let (tx, ty) = rt.find("pop/trigger").unwrap();
        rt.pointer_down(tx, ty);
        rt.pointer_up(tx, ty);
        assert!(!rt.frame(0.016), "settled popup must remain 0-FPS idle");
        assert!(rt.state.open);

        // Inside click does not close popup.
        let (ix, iy) = rt.find("pop/inside-btn").unwrap();
        rt.pointer_down(ix, iy);
        rt.pointer_up(ix, iy);
        rt.frame(0.016);
        assert!(rt.state.open);
        assert_eq!(rt.state.inside_clicks, 1);

        // Trigger click toggles closed cleanly without double-toggling.
        rt.pointer_down(tx, ty);
        rt.pointer_up(tx, ty);
        rt.frame(0.016);
        assert!(!rt.state.open);

        // Reopen, hover sidebar nav button -> cursor is Pointer, 1 click both closes & fires nav!
        rt.pointer_down(tx, ty);
        rt.pointer_up(tx, ty);
        rt.frame(0.016);
        assert!(rt.state.open);

        let (nx, ny) = rt.find("left-nav-btn").unwrap();
        rt.pointer_move(nx, ny);
        rt.frame(0.016);
        assert_eq!(rt.cursor(), Cursor::Pointer);

        rt.pointer_down(nx, ny);
        rt.pointer_up(nx, ny);
        rt.frame(0.016);
        assert!(!rt.state.open, "popup must close on outside nav click");
        assert_eq!(rt.state.nav_clicks, 1, "sidebar nav action must fire in 1 click");
    }

    #[test]
    fn attach_outside_press_protects_popup_and_trigger_rect() {
        struct State {
            open: bool,
            trigger_rect: Live<[f32; 4]>,
            outside_clicks: usize,
            inside_clicks: usize,
            store: WidgetStore,
        }

        impl Default for State {
            fn default() -> Self {
                Self {
                    open: false,
                    trigger_rect: Live::new([0.0; 4]),
                    outside_clicks: 0,
                    inside_clicks: 0,
                    store: WidgetStore::default(),
                }
            }
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(
                theme,
                ElLocale::en_us(),
                s.store.clone(),
                Rc::new(HeadlessHost::new()),
            );

            let out_btn = el()
                .key("ext-btn")
                .role("button")
                .w(100.0)
                .h(32.0)
                .on_press(|st: &mut State| st.outside_clicks += 1);
            let trig_rect_obs = s.trigger_rect.clone();
            let trig = el()
                .key("cb-trig")
                .role("button")
                .w(120.0)
                .h(32.0)
                .on_layout_any(move |rect, tx| {
                    trig_rect_obs.set(rect);
                    tx.live_only();
                })
                .on_press(|st: &mut State| st.open = true);

            if s.open {
                let trig_rect_chk = s.trigger_rect.clone();
                let card = PopupDismiss::attach_outside_press(
                    col()
                        .key("cb-pop")
                        .w(140.0)
                        .h(60.0)
                        .fill(Color::WHITE)
                        .frame_motion(Anim::INSTANT)
                        .transition(Transition::none())
                        .instant_changes()
                        .anchored_fit("cb-trig", Side::Bottom, Align::Start, 4.0)
                        .child(
                            el().key("cb-item")
                                .w(100.0)
                                .h(24.0)
                                .on_press(|st: &mut State| st.inside_clicks += 1),
                        ),
                    move || {
                        let r = trig_rect_chk.get();
                        (r[2] > 0.0 && r[3] > 0.0).then_some(r)
                    },
                    TxHandler::new(|st: &mut State, _| st.open = false),
                );
                ui_cx.push_popup(card);
            }

            ElApp::new(row().padding(16.0).gap(24.0).child(out_btn).child(trig)).build(&ui_cx)
        }

        let mut rt = Runtime::new(
            State::default(),
            view,
            (480.0, 320.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);

        let (tx, ty) = rt.find("cb-trig").unwrap();
        rt.pointer_down(tx, ty);
        rt.pointer_up(tx, ty);
        rt.frame(0.016);
        assert!(rt.state.open);

        // Press inside popup does not close it.
        let (ix, iy) = rt.find("cb-item").unwrap();
        rt.pointer_down(ix, iy);
        rt.pointer_up(ix, iy);
        rt.frame(0.016);
        assert!(rt.state.open);
        assert_eq!(rt.state.inside_clicks, 1);

        // Press inside protected trigger rect does not close it.
        rt.pointer_down(tx, ty);
        rt.pointer_up(tx, ty);
        rt.frame(0.016);
        assert!(rt.state.open);

        // Press on outside button closes popup and activates button in 1 click.
        let (ox, oy) = rt.find("ext-btn").unwrap();
        rt.pointer_down(ox, oy);
        rt.pointer_up(ox, oy);
        rt.frame(0.016);
        assert!(!rt.state.open);
        assert_eq!(rt.state.outside_clicks, 1);
    }
}
