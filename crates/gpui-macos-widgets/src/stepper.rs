//! Native macOS numeric [`Stepper`] (`NSStepper`) with both button stepping and manual input.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, RenderOnce, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_symbols::{Icon, SfSymbol, SymbolWeight};
use gpui_macos_theme::ActiveTheme;

type StepperChangeHandler = Rc<dyn Fn(&i32, &mut Window, &mut App) + 'static>;

/// Per-widget keyed state enabling direct keyboard editing without changing the public API.
struct StepperEditState {
    focus_handle: FocusHandle,
    /// Active text draft while the user is editing; `None` displays `Stepper::value`.
    draft: Option<String>,
}

/// Stacked up/down numeric stepper paired with an editable value readout.
///
/// Users can click the arrows, focus the value box and type digits directly, or press
/// `Up` / `Down` arrow keys while focused.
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

    /// Called with the clamped next value when stepped or edited manually.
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

/// Parses an editable numeric draft string and clamps to `[min, max]`.
///
/// Returns `None` for incomplete inputs like `""` or `"-"`.
fn parse_draft(draft: &str, min: i32, max: i32) -> Option<i32> {
    let trimmed = draft.trim();
    if trimmed.is_empty() || trimmed == "-" {
        return None;
    }
    let parsed = trimmed.parse::<i32>().ok()?;
    Some(clamp_step(parsed, 0, min, max))
}

impl RenderOnce for Stepper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let base_id = self.id;
        let current_value = self.value;
        let min = self.min;
        let max = self.max;
        let step = self.step;
        let allow_negative = min.min(max) < 0;

        let state_id = ElementId::Name(format!("{:?}-edit-state", base_id).into());
        let edit_state = window.use_keyed_state(state_id, cx, |_window, cx| StepperEditState {
            focus_handle: cx.focus_handle(),
            draft: None,
        });

        let focus_handle = edit_state.read(cx).focus_handle.clone();
        let is_focused = focus_handle.is_focused(window);
        let display_text = if is_focused {
            edit_state
                .read(cx)
                .draft
                .clone()
                .unwrap_or_else(|| current_value.to_string())
        } else {
            current_value.to_string()
        };

        let theme = cx.theme();
        let colors = theme.colors;
        let up_val = clamp_step(self.value, self.step, self.min, self.max);
        let down_val = clamp_step(self.value, -self.step, self.min, self.max);
        let can_up = self.value < self.max;
        let can_down = self.value > self.min;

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
            let es = edit_state.clone();
            up_btn = up_btn
                .cursor_pointer()
                .hover(move |s| s.bg(colors.control_hover));
            if let Some(handler) = self.on_change.clone() {
                up_btn = up_btn.on_click(move |_: &ClickEvent, window, cx| {
                    es.update(cx, |s, _| s.draft = None);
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
            let es = edit_state.clone();
            down_btn = down_btn
                .cursor_pointer()
                .hover(move |s| s.bg(colors.control_hover));
            if let Some(handler) = self.on_change.clone() {
                down_btn = down_btn.on_click(move |_: &ClickEvent, window, cx| {
                    es.update(cx, |s, _| s.draft = None);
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

        let fh_click = focus_handle.clone();
        let es_click = edit_state.clone();
        let es_key = edit_state;
        let on_change_key = self.on_change;

        let mut value_row = div()
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .child(display_text);

        if is_focused {
            value_row = value_row.child(div().w(px(1.5)).h(px(13.0)).bg(colors.accent));
        }

        let input_box = div()
            .id(ElementId::Name(format!("{:?}-input", base_id).into()))
            .flex()
            .items_center()
            .justify_center()
            .min_w(px(48.0))
            .h(px(24.0))
            .px(px(8.0))
            .rounded(px(6.0))
            .bg(colors.control_bg)
            .border_1()
            .border_color(if is_focused {
                colors.accent
            } else {
                colors.control_border
            })
            .text_size(theme.typography.body)
            .text_color(colors.label)
            .cursor_text()
            .track_focus(&focus_handle)
            .on_click(move |_: &ClickEvent, window, cx| {
                es_click.update(cx, |s, cx| {
                    if s.draft.is_none() {
                        s.draft = Some(current_value.to_string());
                    }
                    cx.notify();
                });
                fh_click.focus(window, cx);
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let ks = &event.keystroke;
                if ks.modifiers.platform || ks.modifiers.control {
                    return;
                }

                match ks.key.as_str() {
                    "up" => {
                        let next = clamp_step(current_value, step, min, max);
                        es_key.update(cx, |s, cx| {
                            s.draft = Some(next.to_string());
                            cx.notify();
                        });
                        if let Some(handler) = on_change_key.as_ref() {
                            handler(&next, window, cx);
                        }
                    }
                    "down" => {
                        let next = clamp_step(current_value, -step, min, max);
                        es_key.update(cx, |s, cx| {
                            s.draft = Some(next.to_string());
                            cx.notify();
                        });
                        if let Some(handler) = on_change_key.as_ref() {
                            handler(&next, window, cx);
                        }
                    }
                    "enter" | "escape" => {
                        let final_val = es_key.update(cx, |s, cx| {
                            let val = s
                                .draft
                                .take()
                                .and_then(|d| parse_draft(&d, min, max))
                                .unwrap_or(current_value);
                            cx.notify();
                            val
                        });
                        if ks.key == "enter"
                            && let Some(handler) = on_change_key.as_ref()
                        {
                            handler(&final_val, window, cx);
                        }
                    }
                    "backspace" | "delete" => {
                        let parsed = es_key.update(cx, |s, cx| {
                            let d = s.draft.get_or_insert_with(|| current_value.to_string());
                            d.pop();
                            let p = parse_draft(d, min, max);
                            cx.notify();
                            p
                        });
                        if let Some(val) = parsed
                            && let Some(handler) = on_change_key.as_ref()
                        {
                            handler(&val, window, cx);
                        }
                    }
                    _ => {
                        let ch_opt = ks
                            .key_char
                            .as_deref()
                            .and_then(|s| s.chars().next())
                            .or_else(|| {
                                if ks.key.chars().count() == 1 {
                                    ks.key.chars().next()
                                } else {
                                    None
                                }
                            });
                        let Some(ch) = ch_opt else {
                            return;
                        };
                        let is_valid = ch.is_ascii_digit()
                            || (allow_negative && ch == '-');
                        if !is_valid {
                            return;
                        }

                        let parsed = es_key.update(cx, |s, cx| {
                            let d = s.draft.get_or_insert_with(|| current_value.to_string());
                            if ch == '-' {
                                if d.is_empty() {
                                    d.push('-');
                                }
                            } else {
                                d.push(ch);
                            }
                            let p = parse_draft(d, min, max);
                            cx.notify();
                            p
                        });
                        if let Some(val) = parsed
                            && let Some(handler) = on_change_key.as_ref()
                        {
                            handler(&val, window, cx);
                        }
                    }
                }
            })
            .child(value_row);

        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .child(input_box)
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

    #[test]
    fn parse_draft_clamps_and_rejects_incomplete() {
        assert_eq!(parse_draft("", 0, 100), None);
        assert_eq!(parse_draft("-", -10, 10), None);
        assert_eq!(parse_draft("42", 0, 100), Some(42));
        assert_eq!(parse_draft("999", 0, 20), Some(20));
        assert_eq!(parse_draft("-5", 0, 20), Some(0));
        assert_eq!(parse_draft("-5", -10, 20), Some(-5));
    }
}
