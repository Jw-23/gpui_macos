//! Native macOS capsule switch (`NSSwitch` / SwiftUI `Toggle`).

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_core::{Disableable, Sizable};
use gpui_macos_theme::{ActiveTheme, ControlSize};

type ToggleChangeHandler = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// macOS capsule switch control.
#[derive(IntoElement)]
pub struct Toggle {
    id: ElementId,
    checked: bool,
    label: Option<SharedString>,
    size: ControlSize,
    disabled: bool,
    on_change: Option<ToggleChangeHandler>,
}

impl Toggle {
    /// Creates a new toggle switch.
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Self {
        Self {
            id: id.into(),
            checked,
            label: None,
            size: ControlSize::Regular,
            disabled: false,
            on_change: None,
        }
    }

    /// Optional label displayed beside the switch.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Called with the new boolean value when toggled.
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl Sizable for Toggle {
    fn with_size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }
}

impl Disableable for Toggle {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Toggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let is_active = window.is_window_active();

        let (track_w, track_h, thumb_size, pad) = match self.size {
            ControlSize::Mini => (px(24.0), px(14.0), px(10.0), px(2.0)),
            ControlSize::Small => (px(28.0), px(16.0), px(12.0), px(2.0)),
            ControlSize::Regular => (px(36.0), px(20.0), px(16.0), px(2.0)),
            ControlSize::Large => (px(42.0), px(24.0), px(20.0), px(2.0)),
        };

        let track_bg = if self.checked {
            if is_active {
                colors.accent
            } else {
                colors.tertiary_label
            }
        } else {
            colors.track_bg
        };

        let thumb = div()
            .size(thumb_size)
            .rounded_full()
            .bg(gpui::white())
            .shadow(theme.shadows.control.clone());

        let track = div()
            .flex()
            .flex_row()
            .items_center()
            .w(track_w)
            .h(track_h)
            .p(pad)
            .rounded_full()
            .bg(track_bg)
            .when_some(
                if self.checked { Some(()) } else { None },
                |d, _| d.justify_end(),
            )
            .child(thumb);

        let mut container = div()
            .id(self.id)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .child(track);

        if let Some(label) = self.label {
            container = container.child(
                div()
                    .text_size(theme.typography.body)
                    .text_color(colors.label)
                    .child(label),
            );
        }

        if self.disabled {
            container.opacity(0.45)
        } else {
            let mut container = container.cursor_pointer();
            let next_value = !self.checked;
            if let Some(handler) = self.on_change {
                container = container.on_click(move |_: &ClickEvent, window, cx| {
                    handler(&next_value, window, cx);
                });
            }
            container
        }
    }
}

use gpui::prelude::FluentBuilder;
