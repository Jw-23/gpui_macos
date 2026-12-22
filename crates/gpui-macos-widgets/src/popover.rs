//! Anchored in-window floating [`Popover`] built on GPUI's `deferred()` + `anchored()`.

use gpui::{
    Anchor, AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    Styled, Window, anchored, deferred, div, px,
};
use gpui_macos_theme::ActiveTheme;

/// Floating popover panel anchored beneath a trigger element.
#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    open: bool,
    trigger: Option<AnyElement>,
    content: Option<AnyElement>,
}

impl Popover {
    /// Creates a popover anchored to a trigger.
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            trigger: None,
            content: None,
        }
    }

    /// Sets the trigger element that opens the popover.
    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// Sets the floating content displayed inside the popover surface.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

impl RenderOnce for Popover {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let mut root = div().id(self.id).relative();

        if let Some(trigger) = self.trigger {
            root = root.child(trigger);
        }

        if self.open
            && let Some(content) = self.content
        {
            let panel = div()
                .mt(px(6.0))
                .p(px(14.0))
                .min_w(px(240.0))
                .rounded(theme.radii.popover)
                .bg(colors.popup_bg)
                .border_1()
                .border_color(colors.hairline)
                .shadow(theme.shadows.popover.clone())
                .child(content);

            root = root.child(deferred(anchored().anchor(Anchor::TopLeft).child(panel)).with_priority(30));
        }

        root
    }
}
