//! Native macOS numeric [`Stepper`] (`NSStepper`).

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_symbols::{Icon, SfSymbol, SymbolWeight};
use gpui_macos_theme::ActiveTheme;

type StepperChangeHandler = Rc<dyn Fn(&i32, &mut Window, &mut App) + 'static>;

/// Stacked up/down numeric stepper paired with a crisp value readout.
#[derive(IntoElement)]
pub struct Stepper {
    id: ElementId,
    value: i32,
    min: i32,
    max: i32,
    step: i32,
    on_change: Option<StepperChangeHandler>,
}

impl Stepper {
    /// Creates a new stepper with default range `0..=100` and step `1`.
    pub fn new(id: impl Into<ElementId>, value: i32) -> Self {
        Self {
            id: id.into(),
            value,
            min: 0,
            max: 100,
            step: 1,
            on_change: None,
        }
    }

    /// Sets the inclusive minimum value.
    pub fn min(mut self, min: i32) -> Self {
        self.min = min;
        self
    }

    /// Sets the inclusive maximum value.
    pub fn max(mut self, max: i32) -> Self {
        self.max = max;
        self
    }

    /// Sets the increment/decrement step size.
    pub fn step(mut self, step: i32) -> Self {
        self.step = step.max(1);
        self
    }

    /// Called with the clamped next value when incremented or decremented.
    pub fn on_change(mut self, handler: impl Fn(&i32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// Computes the next stepper value clamped to `[min, max]`.
///
/// If `min > max`, the bounds are ordered so clamping never panics.
pub fn clamp_step(value: i32, delta: i32, min: i32, max: i32) -> i32 {
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    value.saturating_add(delta).clamp(lo, hi)
}

impl RenderOnce for Stepper {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let up_val = clamp_step(self.value, self.step, self.min, self.max);
        let down_val = clamp_step(self.value, -self.step, self.min, self.max);
        let can_up = self.value < self.max;
        let can_down = self.value > self.min;
        let base_id = self.id;

        let mut up_btn = div()
            .id(ElementId::Name(format!("{:?}-up", base_id).into()))
            .flex()
            .items_center()
            .justify_center()
            .w(px(20.0))
            .h(px(12.0))
            .border_b_1()
            .border_color(colors.separator)
            .child(
                Icon::new(SfSymbol::ChevronUp)
                    .point_size(px(8.0))
                    .weight(SymbolWeight::Bold)
                    .color(if can_up {
                        colors.label
                    } else {
                        colors.tertiary_label
                    }),
            );

        if can_up {
            up_btn = up_btn
                .cursor_pointer()
                .hover(move |s| s.bg(colors.control_hover));
            if let Some(handler) = self.on_change.clone() {
                up_btn = up_btn.on_click(move |_: &ClickEvent, window, cx| {
                    handler(&up_val, window, cx);
                });
            }
        }

        let mut down_btn = div()
            .id(ElementId::Name(format!("{:?}-down", base_id).into()))
            .flex()
            .items_center()
            .justify_center()
            .w(px(20.0))
            .h(px(12.0))
            .child(
                Icon::new(SfSymbol::ChevronDown)
                    .point_size(px(8.0))
                    .weight(SymbolWeight::Bold)
                    .color(if can_down {
                        colors.label
                    } else {
                        colors.tertiary_label
                    }),
            );

        if can_down {
            down_btn = down_btn
                .cursor_pointer()
                .hover(move |s| s.bg(colors.control_hover));
            if let Some(handler) = self.on_change {
                down_btn = down_btn.on_click(move |_: &ClickEvent, window, cx| {
                    handler(&down_val, window, cx);
                });
            }
        }

        let buttons = div()
            .flex()
            .flex_col()
            .rounded(px(5.0))
            .bg(colors.control_bg)
            .border_1()
            .border_color(colors.control_border)
            .shadow(theme.shadows.control.clone())
            .overflow_hidden()
            .child(up_btn)
            .child(down_btn);

        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_w(px(44.0))
                    .h(px(24.0))
                    .px(px(8.0))
                    .rounded(px(6.0))
                    .bg(colors.control_bg)
                    .border_1()
                    .border_color(colors.control_border)
                    .text_size(theme.typography.body)
                    .text_color(colors.label)
                    .child(self.value.to_string()),
            )
            .child(buttons)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepper_clamps_bounds() {
        assert_eq!(clamp_step(5, 3, 0, 10), 8);
        assert_eq!(clamp_step(9, 5, 0, 10), 10);
        assert_eq!(clamp_step(2, -5, 0, 10), 0);
    }

    #[test]
    fn stepper_saturates_on_overflow_and_underflow() {
        assert_eq!(clamp_step(i32::MAX, 10, 0, i32::MAX), i32::MAX);
        assert_eq!(clamp_step(i32::MIN, -10, i32::MIN, 0), i32::MIN);
        assert_eq!(clamp_step(5, 0, 0, 10), 5);
        assert_eq!(clamp_step(-5, 1, 0, 10), 0);
        assert_eq!(clamp_step(15, -1, 0, 10), 10);
    }

    #[test]
    fn stepper_handles_inverted_bounds() {
        assert_eq!(clamp_step(5, 3, 10, 0), 8);
        assert_eq!(clamp_step(9, 5, 10, 0), 10);
        assert_eq!(clamp_step(2, -5, 10, 0), 0);
    }
}
