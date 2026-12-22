//! Clean macOS horizontal slider control.

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    StatefulInteractiveElement, Styled, Window, div, px, relative,
};
use gpui_macos_theme::ActiveTheme;

type SliderChangeHandler = Box<dyn Fn(&f32, &mut Window, &mut App) + 'static>;

/// Horizontal macOS slider with track, filled accent bar, and raised circular thumb.
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32,
    on_change: Option<SliderChangeHandler>,
}

impl Slider {
    /// Creates a slider with a normalized value in `0.0..=1.0`.
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            value: value.clamp(0.0, 1.0),
            on_change: None,
        }
    }

    /// Called with the updated value (`0.0..=1.0`) when clicked along the track.
    pub fn on_change(mut self, handler: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let fill = if window.is_window_active() {
            colors.accent
        } else {
            colors.tertiary_label
        };

        let mut bar = div()
            .id(self.id)
            .relative()
            .flex()
            .items_center()
            .w_full()
            .h(px(20.0))
            .cursor_pointer()
            .child(
                div()
                    .w_full()
                    .h(px(4.0))
                    .rounded_full()
                    .bg(colors.track_bg)
                    .child(div().h_full().w(relative(self.value)).rounded_full().bg(fill)),
            )
            .child(
                div()
                    .absolute()
                    .left(relative(self.value))
                    .ml(px(-8.0))
                    .size(px(16.0))
                    .rounded_full()
                    .bg(gpui::white())
                    .border_1()
                    .border_color(colors.hairline)
                    .shadow(theme.shadows.control.clone()),
            );

        if let Some(handler) = self.on_change {
            let current = self.value;
            bar = bar.on_click(move |event: &ClickEvent, window, cx| {
                // Step by 0.25 cycles on simple click; full drag support comes with stateful SliderState.
                let next = if event.position().x > px(0.0) {
                    let stepped = ((current * 4.0).round() + 1.0) / 4.0;
                    if stepped > 1.0 { 0.0 } else { stepped }
                } else {
                    current
                };
                handler(&next, window, cx);
            });
        }

        bar
    }
}
