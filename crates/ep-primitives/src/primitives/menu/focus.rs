//! Shared keyboard/pointer active-item state machine for floating menus.
//!
//! Tracks keyboard-driven active focus (`kb_active_id`), silently tracked pointer hover
//! (`pointer_hovered_id` — updated via `WidgetStore::update_in_place_silent` + `tx.live_only()`
//! and never read during `view()`), and cascading submenu path (`active_path`).

use rune::{El, Key, KeyEvent, Tx};

use crate::store::WidgetStore;

/// Classification of a menu entry for keyboard traversal and submenu expansion.
pub enum MenuNavKind<'a, T> {
    /// Non-interactive item such as a divider or empty spacer.
    Static,
    /// Group header whose child entries participate linearly at the current menu depth.
    Group(&'a [T]),
    /// Actionable leaf item (`menuitem`, `menuitemcheckbox`, `menuitemradio`).
    Leaf,
    /// Expandable submenu item containing child entries for the next depth.
    Submenu(&'a [T]),
}

/// Trait implemented by menu item models (`ContextMenuItem`, `DropdownItem`, etc.) so all
/// floating menus share one keyboard/submenu traversal engine.
pub trait MenuNavItem: Sized {
    /// Stable identifier within the item's enclosing menu level.
    fn nav_id(&self) -> &str;
    /// Whether this entry is disabled and skipped by keyboard traversal.
    fn nav_disabled(&self) -> bool;
    /// Structural navigation role (static, group, leaf, or submenu).
    fn nav_kind(&self) -> MenuNavKind<'_, Self>;
}

/// Result of dispatching a [`KeyEvent`] through [`handle_menu_key`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuKeyOutcome {
    /// Key was not handled (e.g., modifier chord or unrelated character).
    Ignored,
    /// Focus or submenu state changed inside `MenuFocusState`.
    Handled,
    /// Dismiss the enclosing menu overlay (`Escape`).
    Close { restore_focus: bool },
    /// Activate the leaf item with this identifier (`Enter` or `Space`).
    Activate(String),
}

/// Shared runtime focus/active-path state embedded inside each menu widget's `WidgetStore` entry.
///
/// Keeps pointer-only hover transitions completely commit-free:
/// - `kb_active_id` is read during `view()` and renders the single keyboard-active row highlight
///   while suppressing competing pointer hover fills so mouse + keyboard never double-highlight.
/// - `pointer_hovered_id` is updated silently (`update_in_place_silent` + `tx.live_only()`) and
///   **never** read during `view()`; keyboard handlers consult it solely as the starting anchor
///   when handing control from mouse to keyboard.
/// - `active_path` records the open cascading submenu IDs from depth `0` downward.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MenuFocusState {
    pub kb_active_id: Option<String>,
    pub pointer_hovered_id: Option<String>,
    pub active_path: Vec<String>,
    pub kb_pointer_anchor: Option<[f32; 2]>,
}

impl MenuFocusState {
    /// Clears keyboard focus, pointer anchor, hovered ID, and open submenu path.
    pub fn reset(&mut self) {
        self.kb_active_id = None;
        self.pointer_hovered_id = None;
        self.active_path.clear();
        self.kb_pointer_anchor = None;
    }

    /// Resets state and activates the first enabled item for keyboard-triggered openings
    /// (`Shift+F10`, `Menu` key).
    pub fn open_keyboard<T: MenuNavItem>(&mut self, root_items: &[T]) {
        self.reset();
        self.kb_active_id = first_enabled_id(root_items);
    }

    /// Returns `true` when keyboard navigation currently owns active row highlighting.
    pub fn is_keyboard_mode(&self) -> bool {
        self.kb_active_id.is_some()
    }

    /// Returns `true` when the row `(depth, id)` should render in its active/highlighted state
    /// (either targeted by keyboard focus or heading the open submenu at `depth`).
    pub fn is_row_active(&self, depth: usize, id: &str) -> bool {
        self.kb_active_id.as_deref() == Some(id)
            || self.active_path.get(depth).is_some_and(|p| p == id)
    }

    /// Handles pointer entry into row `(depth, id)`.
    ///
    /// Returns `(need_commit, path_changed)`. When `need_commit == false`, callers should keep
    /// pointer tracking silent (`store.update_in_place_silent` + `tx.live_only()`).
    pub fn on_row_hover_enter(
        &mut self,
        depth: usize,
        id: &str,
        is_submenu: bool,
        open_submenu: bool,
    ) -> (bool, bool) {
        self.pointer_hovered_id = Some(id.to_owned());
        let mut need_commit = false;
        let mut path_changed = false;
        if self.kb_active_id.take().is_some() {
            self.kb_pointer_anchor = None;
            need_commit = true;
        }
        if is_submenu {
            if open_submenu && self.active_path.get(depth).map(String::as_str) != Some(id) {
                self.active_path.truncate(depth);
                self.active_path.push(id.to_owned());
                need_commit = true;
                path_changed = true;
            }
        } else if self.active_path.len() > depth {
            self.active_path.truncate(depth);
            need_commit = true;
            path_changed = true;
        }
        (need_commit, path_changed)
    }

    /// Handles pointer exit from row `id`.
    pub fn on_row_hover_leave(&mut self, id: &str) {
        if self.pointer_hovered_id.as_deref() == Some(id) {
            self.pointer_hovered_id = None;
        }
    }

    /// Exits keyboard mode when the pointer moves more than `2.0px` over an open menu card.
    ///
    /// Returns `true` when `kb_active_id` was cleared and a view commit is needed.
    pub fn on_card_pointer_move(&mut self, xy: [f32; 2]) -> bool {
        if self.kb_active_id.is_none() {
            return false;
        }
        let Some([ax, ay]) = self.kb_pointer_anchor else {
            self.kb_pointer_anchor = Some(xy);
            return false;
        };
        if (xy[0] - ax).hypot(xy[1] - ay) > 2.0 {
            self.kb_active_id = None;
            self.kb_pointer_anchor = None;
            true
        } else {
            false
        }
    }
}

fn collect_interactive_ids<'a, T: MenuNavItem>(items: &'a [T], out: &mut Vec<&'a str>) {
    for item in items {
        match item.nav_kind() {
            MenuNavKind::Static => {}
            MenuNavKind::Group(children) => {
                if !item.nav_disabled() {
                    collect_interactive_ids(children, out);
                }
            }
            MenuNavKind::Leaf | MenuNavKind::Submenu(_) => {
                if !item.nav_disabled() {
                    out.push(item.nav_id());
                }
            }
        }
    }
}

/// Finds an interactive (non-disabled leaf or submenu) entry by `id` at the current level,
/// descending transparently into non-disabled `Group` wrappers.
pub fn find_interactive_item<'a, T: MenuNavItem>(items: &'a [T], id: &str) -> Option<&'a T> {
    for item in items {
        match item.nav_kind() {
            MenuNavKind::Static => {}
            MenuNavKind::Group(children) => {
                if !item.nav_disabled()
                    && let Some(found) = find_interactive_item(children, id)
                {
                    return Some(found);
                }
            }
            MenuNavKind::Leaf | MenuNavKind::Submenu(_) => {
                if !item.nav_disabled() && item.nav_id() == id {
                    return Some(item);
                }
            }
        }
    }
    None
}

/// Resolves the item slice at submenu `path` starting from `root`.
pub fn items_at_path<'a, T: MenuNavItem>(root: &'a [T], path: &[String]) -> Option<&'a [T]> {
    let mut cur = root;
    for seg in path {
        let found = find_interactive_item(cur, seg)?;
        match found.nav_kind() {
            MenuNavKind::Submenu(children) => cur = children,
            _ => return None,
        }
    }
    Some(cur)
}

/// Returns the first enabled interactive item ID at `items` (flattening groups).
pub fn first_enabled_id<T: MenuNavItem>(items: &[T]) -> Option<String> {
    let mut ids = Vec::new();
    collect_interactive_ids(items, &mut ids);
    ids.first().map(|&id| id.to_owned())
}

/// Steps relative to `current` by `delta` with wrap-around across enabled items at `items`.
pub fn step_active_id<T: MenuNavItem>(
    items: &[T],
    current: Option<&str>,
    delta: isize,
) -> Option<String> {
    let mut ids = Vec::new();
    collect_interactive_ids(items, &mut ids);
    if ids.is_empty() {
        return None;
    }
    let next = match current.and_then(|c| ids.iter().position(|id| *id == c)) {
        Some(i) => (i as isize + delta).rem_euclid(ids.len() as isize) as usize,
        None if delta >= 0 => 0,
        None => ids.len() - 1,
    };
    Some(ids[next].to_owned())
}

/// Processes arrow, Home/End, Enter/Space, and Escape navigation for any [`MenuNavItem`] tree.
pub fn handle_menu_key<T: MenuNavItem>(
    ev: &KeyEvent,
    root_items: &[T],
    state: &mut MenuFocusState,
) -> MenuKeyOutcome {
    if ev.mods.alt || ev.mods.ctrl || ev.mods.cmd || (ev.mods.logo && !ev.mods.cmd) {
        return MenuKeyOutcome::Ignored;
    }
    let Some(depth_items) = items_at_path(root_items, &state.active_path) else {
        return MenuKeyOutcome::Ignored;
    };
    let anchor = state
        .kb_active_id
        .as_deref()
        .or(state.pointer_hovered_id.as_deref());

    match &ev.key {
        Key::Escape => MenuKeyOutcome::Close {
            restore_focus: true,
        },
        Key::Down => {
            if let Some(target) = step_active_id(depth_items, anchor, 1) {
                state.kb_active_id = Some(target);
                state.kb_pointer_anchor = None;
            }
            MenuKeyOutcome::Handled
        }
        Key::Up => {
            if let Some(target) = step_active_id(depth_items, anchor, -1) {
                state.kb_active_id = Some(target);
                state.kb_pointer_anchor = None;
            }
            MenuKeyOutcome::Handled
        }
        Key::Home => {
            if let Some(target) = first_enabled_id(depth_items) {
                state.kb_active_id = Some(target);
                state.kb_pointer_anchor = None;
            }
            MenuKeyOutcome::Handled
        }
        Key::End => {
            if let Some(target) = step_active_id(depth_items, None, -1) {
                state.kb_active_id = Some(target);
                state.kb_pointer_anchor = None;
            }
            MenuKeyOutcome::Handled
        }
        Key::Right => {
            let Some(hid) = anchor else {
                return MenuKeyOutcome::Ignored;
            };
            let Some(item) = find_interactive_item(depth_items, hid) else {
                return MenuKeyOutcome::Ignored;
            };
            if let MenuNavKind::Submenu(children) = item.nav_kind() {
                state.active_path.push(item.nav_id().to_owned());
                state.kb_active_id = first_enabled_id(children);
                state.kb_pointer_anchor = None;
                return MenuKeyOutcome::Handled;
            }
            MenuKeyOutcome::Ignored
        }
        Key::Left if !state.active_path.is_empty() => {
            if let Some(pid) = state.active_path.pop() {
                state.kb_active_id = Some(pid);
                state.kb_pointer_anchor = None;
            }
            MenuKeyOutcome::Handled
        }
        Key::Enter => {
            let Some(hid) = anchor else {
                return MenuKeyOutcome::Ignored;
            };
            let Some(item) = find_interactive_item(depth_items, hid) else {
                return MenuKeyOutcome::Ignored;
            };
            if let MenuNavKind::Submenu(children) = item.nav_kind() {
                state.active_path.push(item.nav_id().to_owned());
                state.kb_active_id = first_enabled_id(children);
                state.kb_pointer_anchor = None;
                MenuKeyOutcome::Handled
            } else {
                MenuKeyOutcome::Activate(item.nav_id().to_owned())
            }
        }
        Key::Text(t) if t == " " => {
            let Some(hid) = anchor else {
                return MenuKeyOutcome::Ignored;
            };
            let Some(item) = find_interactive_item(depth_items, hid) else {
                return MenuKeyOutcome::Ignored;
            };
            if matches!(item.nav_kind(), MenuNavKind::Leaf) {
                MenuKeyOutcome::Activate(item.nav_id().to_owned())
            } else {
                MenuKeyOutcome::Ignored
            }
        }
        _ => MenuKeyOutcome::Ignored,
    }
}

/// Attaches pointer-move exit detection on a menu card **only** while `is_keyboard_mode` is true,
/// so normal mouse hover pays zero per-move handler cost.
#[allow(clippy::too_many_arguments)]
pub fn attach_menu_kb_pointer_exit<R, F>(
    card: El,
    is_keyboard_mode: bool,
    store: WidgetStore,
    scope: String,
    key: String,
    init: fn() -> R,
    access: F,
) -> El
where
    R: Clone + 'static,
    F: Fn(&mut R) -> &mut MenuFocusState + 'static,
{
    if !is_keyboard_mode {
        return card;
    }
    card.on_pointer_move_any(move |ev, tx: &mut Tx| {
        let win = ev.window();
        let xy = [win.x, win.y];
        let mut exited_kb = false;
        store.update_in_place_silent(&scope, &key, init, |rt| {
            exited_kb = access(rt).on_card_pointer_move(xy);
        });
        if exited_kb {
            // Bump scope revision so `cx.memo` callers observe the cleared `kb_active_id`.
            store.update(&scope, &key, init, |_| {});
            tx.instant();
        } else {
            tx.live_only();
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone)]
    struct TestItem {
        id: &'static str,
        disabled: bool,
        is_group: bool,
        children: Vec<TestItem>,
    }

    impl TestItem {
        fn leaf(id: &'static str) -> Self {
            Self {
                id,
                disabled: false,
                is_group: false,
                children: Vec::new(),
            }
        }
        fn disabled(id: &'static str) -> Self {
            Self {
                id,
                disabled: true,
                is_group: false,
                children: Vec::new(),
            }
        }
        fn group(id: &'static str, children: Vec<TestItem>) -> Self {
            Self {
                id,
                disabled: false,
                is_group: true,
                children,
            }
        }
        fn sub(id: &'static str, children: Vec<TestItem>) -> Self {
            Self {
                id,
                disabled: false,
                is_group: false,
                children,
            }
        }
    }

    impl MenuNavItem for TestItem {
        fn nav_id(&self) -> &str {
            self.id
        }
        fn nav_disabled(&self) -> bool {
            self.disabled
        }
        fn nav_kind(&self) -> MenuNavKind<'_, Self> {
            if self.is_group {
                MenuNavKind::Group(&self.children)
            } else if !self.children.is_empty() {
                MenuNavKind::Submenu(&self.children)
            } else {
                MenuNavKind::Leaf
            }
        }
    }

    #[test]
    fn group_flattening_submenu_traversal_and_pointer_handoff() {
        let tree = vec![
            TestItem::disabled("skip"),
            TestItem::group("g1", vec![TestItem::leaf("a"), TestItem::leaf("b")]),
            TestItem::sub("more", vec![TestItem::leaf("m1"), TestItem::leaf("m2")]),
        ];
        let mut st = MenuFocusState::default();
        assert_eq!(first_enabled_id(&tree).as_deref(), Some("a"));

        // Hovering "b" sets silent pointer anchor without entering keyboard mode.
        assert_eq!(st.on_row_hover_enter(0, "b", false, true), (false, false));
        assert!(!st.is_keyboard_mode());
        assert_eq!(st.pointer_hovered_id.as_deref(), Some("b"));

        // ArrowDown from hovered "b" advances straight to "more".
        assert_eq!(
            handle_menu_key(&KeyEvent::from(Key::Down), &tree, &mut st),
            MenuKeyOutcome::Handled
        );
        assert_eq!(st.kb_active_id.as_deref(), Some("more"));

        // ArrowRight opens submenu "more" and focuses "m1".
        assert_eq!(
            handle_menu_key(&KeyEvent::from(Key::Right), &tree, &mut st),
            MenuKeyOutcome::Handled
        );
        assert_eq!(st.active_path, vec!["more".to_owned()]);
        assert_eq!(st.kb_active_id.as_deref(), Some("m1"));

        // Moving pointer > 2px clears keyboard mode cleanly.
        assert!(!st.on_card_pointer_move([10.0, 10.0]));
        assert!(!st.on_card_pointer_move([11.0, 10.5]));
        assert!(st.on_card_pointer_move([14.0, 10.0]));
        assert!(!st.is_keyboard_mode());

        // Hovering leaf at depth 0 closes submenu path.
        assert_eq!(st.on_row_hover_enter(0, "a", false, true), (true, true));
        assert!(st.active_path.is_empty());

        // Leaving clears pointer_hovered_id.
        st.on_row_hover_leave("a");
        assert!(st.pointer_hovered_id.is_none());

        // Enter on active submenu via keyboard activates child navigation.
        st.open_keyboard(&tree);
        assert_eq!(st.kb_active_id.as_deref(), Some("a"));
        assert_eq!(
            handle_menu_key(&KeyEvent::from(Key::Enter), &tree, &mut st),
            MenuKeyOutcome::Activate("a".into())
        );
        assert_eq!(
            handle_menu_key(&KeyEvent::from(Key::End), &tree, &mut st),
            MenuKeyOutcome::Handled
        );
        assert_eq!(
            handle_menu_key(&KeyEvent::from(Key::Enter), &tree, &mut st),
            MenuKeyOutcome::Handled
        );
        assert_eq!(st.active_path, vec!["more".to_owned()]);
        assert_eq!(
            handle_menu_key(&KeyEvent::from(Key::Left), &tree, &mut st),
            MenuKeyOutcome::Handled
        );
        assert!(st.active_path.is_empty());
        assert_eq!(st.kb_active_id.as_deref(), Some("more"));
        assert_eq!(
            handle_menu_key(&KeyEvent::from(Key::Escape), &tree, &mut st),
            MenuKeyOutcome::Close {
                restore_focus: true
            }
        );
    }
}
