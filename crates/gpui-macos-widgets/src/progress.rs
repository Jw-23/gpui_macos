//! Determinate macOS progress bar.

use gpui::{App, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px, relative};
use gpui_macos_theme::ActiveTheme;

/// Horizontal determinate progress indicator.
#[derive(IntoElement)]
pub struct ProgressBar {
    value: f32,
}

impl ProgressBar {
    /// Creates a progress bar clamped to `0.0..=1.0`.
    pub fn new(value: f32) -> Self {
        Self {
            value: value.clamp(0.0, 1.0),
        }
    }
}

impl RenderOnce for ProgressBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let fill = if window.is_window_active() {
            colors.accent
        } else {
            colors.tertiary_label
        };

        div()
            .w_full()
            .h(px(6.0))
            .rounded_full()
            .bg(colors.track_bg)
            .overflow_hidden()
            .child(
                div()
                    .h_full()
                    .w(relative(self.value))
                    .rounded_full()
                    .bg(fill),
            )
    }
}
