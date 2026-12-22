//! Swatch-based macOS [`ColorPicker`] aligned with system accent colors.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_theme::{AccentColor, ActiveTheme};

type ColorPickHandler = Rc<dyn Fn(&AccentColor, &mut Window, &mut App) + 'static>;

/// Inline macOS accent color swatch picker.
#[derive(IntoElement)]
pub struct ColorPicker {
    id: ElementId,
    selected: AccentColor,
    on_change: Option<ColorPickHandler>,
}

impl ColorPicker {
    /// Creates a new color picker showing all 8 standard macOS system colors.
    pub fn new(id: impl Into<ElementId>, selected: AccentColor) -> Self {
        Self {
            id: id.into(),
            selected,
            on_change: None,
        }
    }

    /// Called with the selected [`AccentColor`].
    pub fn on_change(
        mut self,
        handler: impl Fn(&AccentColor, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ColorPicker {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let is_dark = theme.is_dark;
        let base_id = self.id;

        let mut row = div().flex().flex_row().items_center().gap(px(8.0));

        for color in AccentColor::ALL {
            let swatch = color.primary(is_dark);
            let is_sel = color == self.selected;
            let dot_id = ElementId::Name(format!("{:?}-c-{}", base_id, color.label()).into());

            let mut dot = div()
                .id(dot_id)
                .size(px(20.0))
                .rounded_full()
                .bg(swatch)
                .cursor_pointer();

            if is_sel {
                dot = dot.border_2().border_color(theme.colors.label);
            } else {
                dot = dot.border_1().border_color(theme.colors.hairline);
            }

            if let Some(handler) = self.on_change.clone() {
                dot = dot.on_click(move |_: &ClickEvent, window, cx| handler(&color, window, cx));
            }

            row = row.child(dot);
        }

        row
    }
}
