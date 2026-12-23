//! Determinate macOS progress bar with smooth spring width animation.

use gpui::{
    AnimationExt, App, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SpringAnimation, Styled, Window, div, px, relative,
};
use gpui_macos_theme::ActiveTheme;

/// Horizontal determinate progress indicator.
#[derive(IntoElement)]
pub struct ProgressBar {
    id: ElementId,
    value: f32,
}

impl ProgressBar {
    /// Creates a progress bar identified by `id`, clamped to `0.0..=1.0`.
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            value: value.clamp(0.0, 1.0),
        }
    }

    /// Returns the clamped progress value in `0.0..=1.0`.
    pub fn value(&self) -> f32 {
        self.value
    }
}

impl RenderOnce for ProgressBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let spring_cfg = theme.motion.spring_gentle;
        let fill = if window.is_window_active() {
            colors.accent
        } else {
            colors.tertiary_label
        };

        let spring_id = ElementId::Name(format!("{:?}-progress-spring", self.id).into());

        div()
            .id(self.id)
            .w_full()
            .h(px(6.0))
            .rounded_full()
            .bg(colors.track_bg)
            .overflow_hidden()
            .child(
                div().with_spring(
                    spring_id,
                    SpringAnimation::new(spring_cfg).to(self.value),
                    move |el, val| {
                        el.h_full()
                            .w(relative(val.clamp(0.0, 1.0)))
                            .rounded_full()
                            .bg(fill)
                    },
                ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_bar_clamps_bounds() {
        assert_eq!(ProgressBar::new("p1", -0.5).value(), 0.0);
        assert_eq!(ProgressBar::new("p2", 0.42).value(), 0.42);
        assert_eq!(ProgressBar::new("p3", 1.75).value(), 1.0);
    }
}
