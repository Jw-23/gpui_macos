//! Native macOS capsule switch (`NSSwitch` / SwiftUI `Toggle`).

use gpui::{
    AnimationExt, App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, SpringAnimation, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_core::{Disableable, Sizable, lerp_hsla};
use gpui_macos_theme::{ActiveTheme, ControlSize};

type ToggleChangeHandler = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// Returns `(track_w, track_h, thumb_size, pad)` in logical pixels for a [`ControlSize`].
pub fn toggle_metrics(size: ControlSize) -> (f32, f32, f32, f32) {
    match size {
        ControlSize::Mini => (24.0, 14.0, 10.0, 2.0),
        ControlSize::Small => (28.0, 16.0, 12.0, 2.0),
        ControlSize::Regular => (36.0, 20.0, 16.0, 2.0),
        ControlSize::Large => (42.0, 24.0, 20.0, 2.0),
    }
}

/// Returns the horizontal travel distance in logical pixels of the toggle thumb.
pub fn toggle_travel(size: ControlSize) -> f32 {
    let (track_w, _, thumb_size, pad) = toggle_metrics(size);
    (track_w - thumb_size - pad * 2.0).max(0.0)
}

/// macOS capsule switch control with spring-animated thumb and track color interpolation.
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
        let spring_cfg = theme.motion.spring_snappy;
        let thumb_shadow = theme.shadows.control.clone();
        let is_active = window.is_window_active();

        let (track_w, track_h, thumb_size, pad) = toggle_metrics(self.size);
        let travel = toggle_travel(self.size);

        let off_bg = colors.track_bg;
        let on_bg = if is_active {
            colors.accent
        } else {
            colors.tertiary_label
        };

        let target = if self.checked { 1.0_f32 } else { 0.0_f32 };
        let spring_id = ElementId::Name(format!("{:?}-toggle-spring", self.id).into());

        let track = div()
            .with_spring(
                spring_id,
                SpringAnimation::new(spring_cfg).to(target),
                move |el, t| {
                    let bg = lerp_hsla(off_bg, on_bg, t);
                    let offset_x = (travel * t).clamp(-1.0, travel + 1.0);
                    el.flex()
                        .flex_row()
                        .items_center()
                        .w(px(track_w))
                        .h(px(track_h))
                        .p(px(pad))
                        .rounded_full()
                        .bg(bg)
                        .child(
                            div()
                                .ml(px(offset_x))
                                .size(px(thumb_size))
                                .rounded_full()
                                .bg(gpui::white())
                                .shadow(thumb_shadow),
                        )
                },
            );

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_travel_is_positive_and_scales_with_size() {
        let sizes = [
            ControlSize::Mini,
            ControlSize::Small,
            ControlSize::Regular,
            ControlSize::Large,
        ];
        let travels: Vec<f32> = sizes.iter().map(|&s| toggle_travel(s)).collect();
        for (size, travel) in sizes.iter().zip(travels.iter()) {
            let (tw, th, thumb, pad) = toggle_metrics(*size);
            assert!(*travel > 0.0, "travel must be positive for {size:?}");
            assert!((thumb + pad * 2.0 - th).abs() < 1e-4);
            assert!((thumb + pad * 2.0 + travel - tw).abs() < 1e-4);
        }
        assert!(travels[0] < travels[1]);
        assert!(travels[1] < travels[2]);
        assert!(travels[2] < travels[3]);
    }
}
