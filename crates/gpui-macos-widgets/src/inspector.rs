//! Trailing [`InspectorPanel`] and aligned [`KeyValueRow`] metadata controls.

use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    Styled, Window, div, px,
};
use gpui_macos_theme::ActiveTheme;

/// Aligned key–value metadata row commonly used inside inspectors.
#[derive(IntoElement)]
pub struct KeyValueRow {
    label: SharedString,
    value: SharedString,
}

impl KeyValueRow {
    /// Creates a new key–value row.
    pub fn new(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
        }
    }
}

impl RenderOnce for KeyValueRow {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .py(px(4.0))
            .text_size(px(12.0))
            .child(div().text_color(colors.secondary_label).child(self.label))
            .child(
                div()
                    .text_color(colors.label)
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.value),
            )
    }
}

/// Collapsible trailing inspector panel (Xcode / Finder Info style).
#[derive(IntoElement)]
pub struct InspectorPanel {
    title: SharedString,
    width: Pixels,
    children: Vec<AnyElement>,
}

impl InspectorPanel {
    /// Creates a new inspector panel with standard 250pt width.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            width: px(250.0),
            children: Vec::new(),
        }
    }

    /// Sets the panel width.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = width.into();
        self
    }

    /// Appends a child element inside the inspector body.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for InspectorPanel {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;

        let mut panel = div()
            .flex()
            .flex_col()
            .w(self.width)
            .h_full()
            .bg(colors.sidebar_bg)
            .border_l_1()
            .border_color(colors.separator)
            .p(px(14.0))
            .gap(px(10.0))
            .flex_shrink_0()
            .child(
                div()
                    .text_size(theme.typography.headline)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.label)
                    .pb(px(6.0))
                    .border_b_1()
                    .border_color(colors.separator)
                    .child(self.title),
            );

        for child in self.children {
            panel = panel.child(child);
        }

        panel
    }
}
