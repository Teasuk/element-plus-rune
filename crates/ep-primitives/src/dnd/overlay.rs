//! Floating `<DragOverlay>` portal / inline ghost builder for [`super::DndHandle`].

use rune::{Anim, Color, El, Shadow, el};

use ep_tokens::theme::ElTheme;

use crate::context::UiCtx;

use super::context::DndHandle;
use super::types::ActiveDrag;

/// Default visual framing applied by [`DragOverlay`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DragOverlayStyle {
    /// Adds a subtle raised elevation shadow around the rendered overlay ghost.
    #[default]
    Elevated,
    /// Emits only positioning and offset tracking so callers supply custom borders/shadows.
    Raw,
}

/// Portal / floating ghost builder tracking the active pointer displacement at 60+ FPS.
pub struct DragOverlay<'a> {
    dnd: &'a DndHandle,
    key: Option<String>,
    style: DragOverlayStyle,
    match_initial_size: bool,
}

impl<'a> DragOverlay<'a> {
    /// Creates a [`DragOverlay`] bound to `dnd`.
    pub fn new(dnd: &'a DndHandle) -> Self {
        Self {
            dnd,
            key: None,
            style: DragOverlayStyle::Elevated,
            match_initial_size: true,
        }
    }

    /// Overrides the overlay element key (defaults to `"{dnd.id}/drag-overlay"`).
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// Configures whether [`DragOverlay`] wraps the ghost in a raised elevation shadow.
    pub fn style(mut self, style: DragOverlayStyle) -> Self {
        self.style = style;
        self
    }

    /// Locks overlay width/height to `active.initial_rect` (default `true`).
    pub fn match_initial_size(mut self, match_size: bool) -> Self {
        self.match_initial_size = match_size;
        self
    }

    fn build_ghost(
        self,
        active: &ActiveDrag,
        pos: [f32; 2],
        theme: &ElTheme,
        render: impl FnOnce(&ActiveDrag) -> El,
    ) -> El {
        let key = self
            .key
            .unwrap_or_else(|| format!("{}/drag-overlay", self.dnd.id()));
        let mut ghost = el()
            .key(key)
            .absolute(pos[0], pos[1])
            .offset(active.delta[0], active.delta[1])
            .offset_motion(Anim::INSTANT)
            .transition(rune::Transition::none())
            .raise()
            .inert()
            .instant_changes()
            .child(render(active));
        if self.match_initial_size {
            ghost = ghost
                .w(active.initial_rect[2].max(1.0))
                .h(active.initial_rect[3].max(1.0));
        }
        if self.style == DragOverlayStyle::Elevated {
            let shadow_color = Color::BLACK.alpha(if theme.dark { 0.42 } else { 0.14 });
            ghost = ghost.box_shadow(Shadow {
                y: 6.0,
                blur: 16.0,
                color: shadow_color,
                ..Shadow::default()
            });
        }
        ghost
    }

    /// Builds and pushes a portal overlay into `cx.push_popup` when a drag is active.
    pub fn push(self, cx: &UiCtx, render: impl FnOnce(&ActiveDrag) -> El) {
        let Some(active) = self.dnd.active().filter(|a| a.active) else {
            return;
        };
        let pos = [active.initial_rect[0], active.initial_rect[1]];
        let ghost = self.build_ghost(&active, pos, cx.theme(), render);
        cx.push_popup(ghost);
    }

    /// Builds an inline ghost positioned relative to a local container `origin` (`[x, y]`).
    pub fn build_inline(
        self,
        origin: [f32; 2],
        theme: &ElTheme,
        render: impl FnOnce(&ActiveDrag) -> El,
    ) -> Option<El> {
        let active = self.dnd.active().filter(|a| a.active)?;
        let pos = [
            (active.initial_rect[0] - origin[0]).max(0.0),
            (active.initial_rect[1] - origin[1]).max(0.0),
        ];
        Some(self.build_ghost(&active, pos, theme, render))
    }
}
