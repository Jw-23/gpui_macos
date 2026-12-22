//! Collapsible macOS [`DisclosureGroup`] / accordion section.

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_symbols::{Icon, SfSymbol, SymbolWeight};
use gpui_macos_theme::ActiveTheme;

type ToggleHandler = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// Expandable content group with a native disclosure chevron.
#[derive(IntoElement)]
pub struct DisclosureGroup {
    id: ElementId,
    title: SharedString,
    expanded: bool,
    content: Option<AnyElement>,
    on_toggle: Option<ToggleHandler>,
}

impl DisclosureGroup {
    /// Creates a new disclosure group.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>, expanded: bool) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            expanded,
            content: None,
            on_toggle: None,
        }
    }

    /// Sets the collapsible body element.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Called with the next `expanded` state when clicked.
    pub fn on_toggle(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for DisclosureGroup {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let next = !self.expanded;

        let mut header = div()
            .id(self.id)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .py(px(6.0))
            .px(px(8.0))
            .rounded(px(6.0))
            .cursor_pointer()
            .hover(move |s| s.bg(colors.control_hover))
            .child(
                Icon::new(if self.expanded {
                    SfSymbol::ChevronDown
                } else {
                    SfSymbol::ChevronRight
                })
                .point_size(px(10.0))
                .weight(SymbolWeight::Semibold)
                .color(colors.secondary_label),
            )
            .child(
                div()
                    .text_size(theme.typography.body)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(colors.label)
                    .child(self.title),
            );

        if let Some(handler) = self.on_toggle {
            header = header.on_click(move |_: &ClickEvent, window, cx| handler(&next, window, cx));
        }

        let mut outer = div()
            .flex()
            .flex_col()
            .w_full()
            .rounded(theme.radii.card)
            .bg(colors.group_bg)
            .border_1()
            .border_color(colors.hairline)
            .p(px(6.0))
            .child(header);

        if self.expanded
            && let Some(content) = self.content
        {
            outer = outer.child(div().px(px(22.0)).pb(px(10.0)).pt(px(4.0)).child(content));
        }

        outer
    }
}
