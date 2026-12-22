//! Modal backdrop scrim and keyboard focus ring helpers.

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, RenderOnce,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_theme::ActiveTheme;

type BackdropClickHandler = Box<dyn Fn(&mut Window, &mut App) + 'static>;

/// Full-window dimming scrim used behind modal `Sheet`, `AlertDialog`, and `CommandPalette`.
#[derive(IntoElement)]
pub struct Backdrop {
    id: ElementId,
    on_click: Option<BackdropClickHandler>,
}

impl Backdrop {
    /// Creates a modal backdrop scrim.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            on_click: None,
        }
    }

    /// Called when the user clicks outside the modal content.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Backdrop {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut scrim = div()
            .id(self.id)
            .absolute()
            .inset_0()
            .bg(cx.theme().colors.backdrop);

        if let Some(handler) = self.on_click {
            scrim = scrim.on_click(move |_: &ClickEvent, window, cx| handler(window, cx));
        }

        scrim
    }
}

/// Applies a consistent macOS keyboard focus ring around an element.
pub fn focus_ring(el: gpui::Div, focused: bool, cx: &App) -> gpui::Div {
    if focused {
        el.border_2()
            .border_color(cx.theme().colors.focus_ring)
            .rounded(px(8.0))
    } else {
        el
    }
}
