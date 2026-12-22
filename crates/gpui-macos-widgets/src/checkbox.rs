//! Native macOS Checkbox (including indeterminate) and RadioButton controls.

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_core::Disableable;
use gpui_macos_symbols::{Icon, SfSymbol, SymbolWeight};
use gpui_macos_theme::ActiveTheme;

type ChangeHandler = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;
type SelectHandler = Box<dyn Fn(&mut Window, &mut App) + 'static>;

/// Three-state value for [`Checkbox`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CheckboxState {
    /// Unchecked.
    #[default]
    Unchecked,
    /// Checked.
    Checked,
    /// Mixed / indeterminate state (renders a horizontal dash).
    Indeterminate,
}

impl From<bool> for CheckboxState {
    fn from(checked: bool) -> Self {
        if checked {
            Self::Checked
        } else {
            Self::Unchecked
        }
    }
}

/// Native macOS checkbox using crisp SF Symbol check/minus glyphs.
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    state: CheckboxState,
    label: Option<SharedString>,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

impl Checkbox {
    /// Creates a checkbox with the given element ID and state.
    pub fn new(id: impl Into<ElementId>, state: impl Into<CheckboxState>) -> Self {
        Self {
            id: id.into(),
            state: state.into(),
            label: None,
            disabled: false,
            on_change: None,
        }
    }

    /// Attaches a label to the right of the checkbox.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Called with the toggled boolean value when clicked.
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl Disableable for Checkbox {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let is_filled = !matches!(self.state, CheckboxState::Unchecked);
        let next_value = matches!(self.state, CheckboxState::Unchecked);
        let is_active = window.is_window_active();

        let box_bg = if is_filled {
            if is_active {
                colors.accent
            } else {
                colors.tertiary_label
            }
        } else {
            colors.control_bg
        };

        let mut glyph = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(15.0))
            .rounded(px(4.0))
            .bg(box_bg)
            .border_1()
            .border_color(if is_filled {
                box_bg
            } else {
                colors.control_border
            });

        match self.state {
            CheckboxState::Checked => {
                glyph = glyph.child(
                    Icon::new(SfSymbol::Checkmark)
                        .point_size(px(9.5))
                        .weight(SymbolWeight::Bold)
                        .color(colors.accent_text),
                );
            }
            CheckboxState::Indeterminate => {
                glyph = glyph.child(
                    Icon::new(SfSymbol::Minus)
                        .point_size(px(9.5))
                        .weight(SymbolWeight::Bold)
                        .color(colors.accent_text),
                );
            }
            CheckboxState::Unchecked => {}
        }

        let mut row = div()
            .id(self.id)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(7.0))
            .child(glyph);

        if let Some(label) = self.label {
            row = row.child(
                div()
                    .text_size(theme.typography.body)
                    .text_color(colors.label)
                    .child(label),
            );
        }

        if self.disabled {
            row.opacity(0.45)
        } else {
            let mut row = row.cursor_pointer();
            if let Some(handler) = self.on_change {
                row = row.on_click(move |_: &ClickEvent, window, cx| {
                    handler(&next_value, window, cx);
                });
            }
            row
        }
    }
}

/// Native macOS circular radio button.
#[derive(IntoElement)]
pub struct RadioButton {
    id: ElementId,
    selected: bool,
    label: Option<SharedString>,
    disabled: bool,
    on_select: Option<SelectHandler>,
}

impl RadioButton {
    /// Creates a radio button with the given ID and selection state.
    pub fn new(id: impl Into<ElementId>, selected: bool) -> Self {
        Self {
            id: id.into(),
            selected,
            label: None,
            disabled: false,
            on_select: None,
        }
    }

    /// Attaches a label to the right of the radio button.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Called when the radio button is selected.
    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Box::new(handler));
        self
    }
}

impl Disableable for RadioButton {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for RadioButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let is_active = window.is_window_active();

        let outer_bg = if self.selected {
            if is_active {
                colors.accent
            } else {
                colors.tertiary_label
            }
        } else {
            colors.control_bg
        };

        let mut circle = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(15.0))
            .rounded_full()
            .bg(outer_bg)
            .border_1()
            .border_color(if self.selected {
                outer_bg
            } else {
                colors.control_border
            });

        if self.selected {
            circle = circle.child(div().size(px(6.0)).rounded_full().bg(colors.accent_text));
        }

        let mut row = div()
            .id(self.id)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(7.0))
            .child(circle);

        if let Some(label) = self.label {
            row = row.child(
                div()
                    .text_size(theme.typography.body)
                    .text_color(colors.label)
                    .child(label),
            );
        }

        if self.disabled {
            row.opacity(0.45)
        } else {
            let mut row = row.cursor_pointer();
            if let Some(handler) = self.on_select {
                row = row.on_click(move |_: &ClickEvent, window, cx| handler(window, cx));
            }
            row
        }
    }
}
