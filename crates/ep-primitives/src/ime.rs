//! Pure-Safe-Rust Web & Desktop IME bridge primitives (`TextEditPool` for native
//! `WebImeTarget::Field` editing + `AppImeState` / [`handle_ime`] for custom-drawn
//! `WebImeTarget::AppCursor` widgets such as `PopupSearchBox`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use rune::{EditLens, Ime, TextEdit, Tx};

use crate::store::WidgetStore;

/// Callback invoked when an active `AppCursor` target commits UTF-8 IME text.
pub type ImeCommitFn = Rc<dyn Fn(&str, &mut Tx) -> bool>;

type TextSlotKey = (Rc<str>, String);

#[derive(Clone, Debug)]
pub(crate) struct PooledTextEdit {
    pub(crate) edit: TextEdit,
    pub(crate) synced_gen: u64,
}

/// Shared uncontrolled `TextEdit` state mirrored into [`WidgetStore`] so
/// `read_uncontrolled_input` / `write_uncontrolled_input` stay coherent with [`TextEditPool`].
#[derive(Clone, Default)]
pub struct TextEditSlotState {
    pub edit: TextEdit,
    /// Monotonic counter incremented ONLY by explicit programmatic writes (`write_slot_text` /
    /// `write_slot_edit`), letting [`TextEditPool`] distinguish external resets from user typing.
    pub write_gen: u64,
}

/// Zero-size marker stored in [`WidgetStore`] to keep live [`TextEditPool`] slots from being GC'd.
#[derive(Clone, Copy, Default)]
struct TextSlotAlive;

/// Immutable O(1) view-time snapshot of [`TextEditPool`] carried by [`UiCtx`](crate::UiCtx).
#[derive(Clone, Default)]
pub struct TextEditPoolSnap(pub(crate) Rc<HashMap<TextSlotKey, PooledTextEdit>>);

impl TextEditPoolSnap {
    pub(crate) fn get(&self, scope: &str, key: &str) -> Option<&PooledTextEdit> {
        self.0.get(&(Rc::from(scope), key.to_owned()))
    }
}

/// App-owned mutable pool backing uncontrolled `rune::text_input` widgets with genuine
/// [`EditLens`] projections (`WebImeTarget::Field`), unlocking full native Web & Desktop IME,
/// live preedit underline, exact caret candidate positioning, selection, and clipboard.
///
/// Store one `TextEditPool` on your root app state `S`, pass it to
/// `ui_ctx.with_text_edit_pool(&s.text_edits, |st: &mut S| &mut st.text_edits)` in `view()`,
/// and optionally call `st.text_edits.gc_stale(&st.store)` in `poll`.
#[derive(Clone, Default)]
pub struct TextEditPool {
    entries: Rc<HashMap<TextSlotKey, PooledTextEdit>>,
    last_gc_epoch: u64,
}

impl fmt::Debug for TextEditPool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TextEditPool")
            .field("entries", &self.entries.len())
            .field("last_gc_epoch", &self.last_gc_epoch)
            .finish()
    }
}

impl TextEditPool {
    /// Creates an empty [`TextEditPool`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns an O(1) read-only snapshot (`Rc::clone`) for the current `view()` pass.
    pub fn snapshot(&self) -> TextEditPoolSnap {
        TextEditPoolSnap(Rc::clone(&self.entries))
    }

    /// Number of currently cached uncontrolled text slots.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` when no uncontrolled text slots are stored.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Reads the current [`TextEdit`] for `(scope, key)` if present.
    pub fn get(&self, scope: &str, key: &str) -> Option<&TextEdit> {
        self.entries
            .get(&(Rc::from(scope), key.to_owned()))
            .map(|e| &e.edit)
    }

    /// Removes any pooled slots whose `(scope, key)` alive marker was swept by `store.finish_frame()`.
    pub fn gc_stale(&mut self, store: &WidgetStore) -> usize {
        let cur_epoch = store.current_epoch();
        if self.entries.is_empty() || cur_epoch == self.last_gc_epoch {
            return 0;
        }
        self.last_gc_epoch = cur_epoch;
        let stale: Vec<TextSlotKey> = self
            .entries
            .keys()
            .filter(|(scope, key)| !store.contains_no_touch::<TextSlotAlive>(scope.as_ref(), key))
            .cloned()
            .collect();
        if stale.is_empty() {
            return 0;
        }
        let map = Rc::make_mut(&mut self.entries);
        let removed = stale.len();
        for k in stale {
            map.remove(&k);
        }
        removed
    }

    /// Returns `&mut TextEdit` for `(scope, key)`, seeding on first access and reconciling
    /// explicit programmatic writes (`write_slot_text` / `write_slot_edit`) from `store`.
    pub fn get_or_insert_mut(
        &mut self,
        store: &WidgetStore,
        scope: &str,
        key: &str,
        seed: &TextEdit,
    ) -> &mut TextEdit {
        if self.entries.len() > 128 && store.current_epoch() != self.last_gc_epoch {
            let _ = self.gc_stale(store);
        }
        let store_slot = store.read_with::<TextEditSlotState, _>(scope, key, |st| {
            (st.write_gen, st.edit.clone())
        });
        let lookup_key: TextSlotKey = (Rc::from(scope), key.to_owned());
        let map = Rc::make_mut(&mut self.entries);
        let entry = map.entry(lookup_key).or_insert_with(|| match &store_slot {
            Some((wgen, ed)) => PooledTextEdit {
                edit: fresh_slot_edit(ed),
                synced_gen: *wgen,
            },
            None => PooledTextEdit {
                edit: fresh_slot_edit(seed),
                synced_gen: 0,
            },
        });
        if let Some((wgen, ed)) = store_slot
            && wgen != entry.synced_gen
        {
            // Keep `TextEdit::model_id()` intact when applying an external reset.
            entry.edit.text.clear();
            entry.edit.text.push_str(&ed.text);
            entry.edit.anchor = ed.anchor;
            entry.edit.focus = ed.focus;
            entry.edit.cancel_composition();
            entry.synced_gen = wgen;
        }
        &mut entry.edit
    }
}

/// Internal context handle sharing the view-time [`TextEditPoolSnap`] and lens factory across
/// derived [`UiCtx`](crate::UiCtx) scopes; released by [`ElApp::build`](crate::app_root::ElApp::build).
#[derive(Clone)]
pub(crate) struct TextEditPoolCtx {
    snap: Rc<RefCell<Option<TextEditPoolSnap>>>,
    make_lens: Rc<dyn Fn(String, String, TextEdit, WidgetStore) -> EditLens>,
}

impl TextEditPoolCtx {
    pub(crate) fn new<S: 'static>(
        snap: TextEditPoolSnap,
        proj: fn(&mut S) -> &mut TextEditPool,
    ) -> Self {
        let make_lens: Rc<dyn Fn(String, String, TextEdit, WidgetStore) -> EditLens> =
            Rc::new(move |scope, key, seed, store| {
                EditLens::from_erased_opt(move |sa| {
                    let pool = proj(sa.cast::<S>()?);
                    Some(pool.get_or_insert_mut(&store, &scope, &key, &seed))
                })
            });
        Self {
            snap: Rc::new(RefCell::new(Some(snap))),
            make_lens,
        }
    }

    pub(crate) fn read_entry(&self, scope: &str, key: &str) -> Option<PooledTextEdit> {
        self.snap.borrow().as_ref()?.get(scope, key).cloned()
    }

    pub(crate) fn lens(
        &self,
        store: &WidgetStore,
        scope: &str,
        key: &str,
        seed: TextEdit,
    ) -> EditLens {
        touch_text_slot_alive(store, scope, key);
        (self.make_lens)(scope.to_owned(), key.to_owned(), seed, store.clone())
    }

    pub(crate) fn release_snap(&self) {
        *self.snap.borrow_mut() = None;
    }
}

/// Marks `(scope, key)` as mounted for [`TextEditPool::gc_stale`].
pub fn touch_text_slot_alive(store: &WidgetStore, scope: &str, key: &str) {
    if !store.contains::<TextSlotAlive>(scope, key) {
        store.set_silent(scope, key, TextSlotAlive);
    }
}

/// Reads the current text buffer stored for an uncontrolled slot in `store`.
pub fn read_slot_text(store: &WidgetStore, scope: &str, key: &str) -> String {
    store
        .read_with::<TextEditSlotState, _>(scope, key, |st| st.edit.text.clone())
        .unwrap_or_default()
}

/// Reads the full [`TextEditSlotState`] for `(scope, key)` from `store`.
pub fn read_slot_state(store: &WidgetStore, scope: &str, key: &str) -> Option<TextEditSlotState> {
    store.get::<TextEditSlotState>(scope, key)
}

/// Programmatically replaces the text of an uncontrolled slot, bumping `write_gen` so any
/// live [`TextEditPool`] slot synchronizes immediately on the next render/edit.
pub fn write_slot_text(store: &WidgetStore, scope: &str, key: &str, text: impl Into<String>) {
    let txt = text.into();
    let _ = store.update::<TextEditSlotState>(scope, key, TextEditSlotState::default, |st| {
        st.edit = TextEdit::new(txt);
        st.write_gen = st.write_gen.wrapping_add(1);
    });
}

/// Programmatically replaces the [`TextEdit`] (including caret/selection) of an uncontrolled slot.
pub fn write_slot_edit(store: &WidgetStore, scope: &str, key: &str, edit: TextEdit) {
    let _ = store.update::<TextEditSlotState>(scope, key, TextEditSlotState::default, |st| {
        st.edit = edit;
        st.write_gen = st.write_gen.wrapping_add(1);
    });
}

/// Mints a fresh [`TextEdit`] with a unique `model_id` so uncontrolled fields seeded from the
/// same template `&TextEdit` never alias focus or history state in Rune's runtime.
fn fresh_slot_edit(src: &TextEdit) -> TextEdit {
    let mut ed = TextEdit::new(src.text.clone());
    let len = ed.text.len();
    let mut a = src.anchor.min(len);
    while a > 0 && !ed.text.is_char_boundary(a) {
        a -= 1;
    }
    let mut f = src.focus.min(len);
    while f > 0 && !ed.text.is_char_boundary(f) {
        f -= 1;
    }
    ed.anchor = a;
    ed.focus = f;
    ed
}

/// Mirrors a live user edit from [`TextEditPool`] back into `store` without bumping `write_gen`.
pub fn mirror_slot_edit(store: &WidgetStore, scope: &str, key: &str, edit: &TextEdit) {
    store.update_in_place_silent::<TextEditSlotState>(
        scope,
        key,
        TextEditSlotState::default,
        |st| {
            st.edit = fresh_slot_edit(edit);
        },
    );
}

/// Mirrors a live user text edit into `store` without bumping `write_gen` or cloning full spans.
pub fn mirror_slot_text(store: &WidgetStore, scope: &str, key: &str, text: &str) {
    store.update_in_place_silent::<TextEditSlotState>(
        scope,
        key,
        TextEditSlotState::default,
        |st| {
            st.edit.text.clear();
            st.edit.text.push_str(text);
            let end = st.edit.text.len();
            st.edit.anchor = end;
            st.edit.focus = end;
        },
    );
}

// ---------------------------------------------------------------------------
// Layer 2: `AppCursor` IME routing for custom-drawn controls (e.g. `PopupSearchBox`)
// ---------------------------------------------------------------------------

const APP_IME_KEY: &str = "__ep_app_ime_state__";

#[derive(Clone, Default)]
struct AppImeState {
    active_scope: String,
    active_key: String,
    active: bool,
    enabled: bool,
    preedit: String,
    cursor: Option<(usize, usize)>,
    last_seen_epoch: u64,
    on_commit: Option<ImeCommitFn>,
}

/// Activates or clears focus ownership for a custom-drawn `.ime_cursor()` control.
pub fn set_app_ime_focus(
    store: &WidgetStore,
    scope: &str,
    key: &str,
    focused: bool,
    on_commit: Option<ImeCommitFn>,
) {
    let cur_epoch = store.current_epoch();
    if !focused {
        let mut deactivated = false;
        store.update_existing_silent::<AppImeState>("", APP_IME_KEY, |st| {
            if st.active && st.active_scope == scope && st.active_key == key {
                st.active = false;
                st.active_scope.clear();
                st.active_key.clear();
                st.preedit.clear();
                st.cursor = None;
                st.on_commit = None;
                deactivated = true;
            }
        });
        if deactivated {
            // Bump root scope revision so memoized subtrees observing preedit refresh cleanly.
            store.remove::<AppImeState>("", APP_IME_KEY);
        }
        return;
    }
    store.update_in_place::<AppImeState>("", APP_IME_KEY, AppImeState::default, |st| {
        let switched = !st.active || st.active_scope != scope || st.active_key != key;
        st.active = true;
        st.active_scope.clear();
        st.active_scope.push_str(scope);
        st.active_key.clear();
        st.active_key.push_str(key);
        if switched {
            st.preedit.clear();
            st.cursor = None;
        }
        st.last_seen_epoch = cur_epoch;
        st.on_commit = on_commit;
    });
}

/// Refreshes the commit callback and mounted epoch for an already-focused custom IME target.
pub fn sync_app_ime_target(
    store: &WidgetStore,
    scope: &str,
    key: &str,
    on_commit: Option<ImeCommitFn>,
) {
    if !store.contains_no_touch::<AppImeState>("", APP_IME_KEY) {
        return;
    }
    let cur_epoch = store.current_epoch();
    store.update_in_place_silent::<AppImeState>("", APP_IME_KEY, AppImeState::default, |st| {
        if st.active && st.active_scope == scope && st.active_key == key {
            st.last_seen_epoch = cur_epoch;
            st.on_commit = on_commit;
        }
    });
}

/// Clears any in-flight preedit text for `(scope, key)` (e.g. on `Escape` or clear button).
pub fn clear_app_ime_preedit(store: &WidgetStore, scope: &str, key: &str) {
    if !store.contains_no_touch::<AppImeState>("", APP_IME_KEY) {
        return;
    }
    let mut cleared = false;
    store.update_existing_silent::<AppImeState>("", APP_IME_KEY, |st| {
        if st.active && st.active_scope == scope && st.active_key == key && !st.preedit.is_empty()
        {
            st.preedit.clear();
            st.cursor = None;
            cleared = true;
        }
    });
    if cleared {
        let _ = store.update::<AppImeState>("", APP_IME_KEY, AppImeState::default, |_| {});
    }
}

/// Returns the active preedit `(text, cursor_range)` if `(scope, key)` currently owns `AppCursor`.
pub fn active_app_ime_preedit(
    store: &WidgetStore,
    scope: &str,
    key: &str,
) -> Option<(String, Option<(usize, usize)>)> {
    store.read_with::<AppImeState, _>("", APP_IME_KEY, |st| {
        if st.active && st.active_scope == scope && st.active_key == key && !st.preedit.is_empty() {
            Some((st.preedit.clone(), st.cursor))
        } else {
            None
        }
    })?
}

/// Returns `true` when `(scope, key)` currently holds active custom `AppCursor` focus.
pub fn is_app_ime_focused(store: &WidgetStore, scope: &str, key: &str) -> bool {
    store
        .read_with::<AppImeState, _>("", APP_IME_KEY, |st| {
            st.active && st.active_scope == scope && st.active_key == key
        })
        .unwrap_or(false)
}

/// Drops any active `AppCursor` target that was not mounted during the current frame epoch
/// (prevents stale `.ime_cursor()` / leaked preedit across popup close or route navigation).
pub fn sweep_stale_app_ime(store: &WidgetStore) {
    let cur_epoch = store.current_epoch();
    let mut stale = false;
    store.update_existing_silent::<AppImeState>("", APP_IME_KEY, |st| {
        if st.active && st.last_seen_epoch < cur_epoch {
            st.active = false;
            st.active_scope.clear();
            st.active_key.clear();
            st.preedit.clear();
            st.cursor = None;
            st.on_commit = None;
            stale = true;
        }
    });
    if stale {
        store.remove_silent::<AppImeState>("", APP_IME_KEY);
    }
}

/// Routes Rune `AppSpec::on_ime` events to the active custom-drawn `AppCursor` target stored
/// in `store` (e.g. `PopupSearchBox` inside `Select`, `TreeSelect`, `Cascader`, or `Transfer`).
pub fn handle_ime(store: &WidgetStore, ime: &Ime, tx: &mut Tx) -> bool {
    if !store.contains_no_touch::<AppImeState>("", APP_IME_KEY) {
        return false;
    }
    match ime {
        Ime::Enabled => {
            store.update_existing_silent::<AppImeState>("", APP_IME_KEY, |st| {
                st.enabled = true;
            });
            false
        }
        Ime::Disabled => {
            let mut had_preedit = false;
            store.update_existing_silent::<AppImeState>("", APP_IME_KEY, |st| {
                st.enabled = false;
                if !st.preedit.is_empty() {
                    st.preedit.clear();
                    st.cursor = None;
                    had_preedit = true;
                }
            });
            if had_preedit {
                let _ = store.update::<AppImeState>("", APP_IME_KEY, AppImeState::default, |_| {});
                tx.instant();
            }
            had_preedit
        }
        Ime::Preedit(text, cursor, _clauses) => {
            let mut handled = false;
            store.update_existing_silent::<AppImeState>("", APP_IME_KEY, |st| {
                if !st.active {
                    return;
                }
                handled = true;
                if text.is_empty() {
                    st.preedit.clear();
                    st.cursor = None;
                } else {
                    st.preedit.clear();
                    st.preedit.push_str(text);
                    st.cursor = *cursor;
                }
            });
            if handled {
                let _ = store.update::<AppImeState>("", APP_IME_KEY, AppImeState::default, |_| {});
                tx.instant();
            }
            handled
        }
        Ime::Commit(text) => {
            let commit_cb = {
                let mut cb = None;
                store.update_existing_silent::<AppImeState>("", APP_IME_KEY, |st| {
                    if !st.active {
                        return;
                    }
                    st.preedit.clear();
                    st.cursor = None;
                    cb = st.on_commit.clone();
                });
                cb
            };
            if let Some(cb) = commit_cb {
                let _ = store.update::<AppImeState>("", APP_IME_KEY, AppImeState::default, |_| {});
                if !text.is_empty() {
                    let ok = cb(text, tx);
                    if ok {
                        tx.instant();
                    }
                    return ok;
                }
                tx.instant();
                return true;
            }
            false
        }
        Ime::Select(_) => false,
    }
}
