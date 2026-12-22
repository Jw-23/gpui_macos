//! Surface [`Card`], bottom window [`StatusBar`], and [`EmptyState`] placeholder view.

use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, px,
};
use gpui_macos_symbols::{Icon, SfSymbol, SymbolWeight};
use gpui_macos_theme::ActiveTheme;

/// Grouped rounded macOS container card.
#[derive(IntoElement)]
pub struct Card {
    children: Vec<AnyElement>,
}

impl Card {
    /// Creates an empty card surface.
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
        }
    }

    /// Appends a child element inside the card.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Card {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let mut el = div()
            .flex()
            .flex_col()
            .w_full()
            .p(px(16.0))
            .rounded(theme.radii.card)
            .bg(colors.group_bg)
            .border_1()
            .border_color(colors.hairline);

        for child in self.children {
            el = el.child(child);
        }
        el
    }
}

/// Subtle bottom window status strip (Finder / Xcode style).
#[derive(IntoElement)]
pub struct StatusBar {
    leading: SharedString,
    trailing: Option<SharedString>,
}

impl StatusBar {
    /// Creates a status bar with leading metadata text.
    pub fn new(leading: impl Into<SharedString>) -> Self {
        Self {
            leading: leading.into(),
            trailing: None,
        }
    }

    /// Adds optional right-aligned status text.
    pub fn trailing(mut self, trailing: impl Into<SharedString>) -> Self {
        self.trailing = Some(trailing.into());
        self
    }
}

impl RenderOnce for StatusBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let mut bar = div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .h(px(26.0))
            .px(px(14.0))
            .bg(colors.toolbar_bg)
            .border_t_1()
            .border_color(colors.separator)
            .text_size(px(11.0))
            .text_color(colors.secondary_label)
            .flex_shrink_0()
            .child(self.leading);

        if let Some(trailing) = self.trailing {
            bar = bar.child(trailing);
        }

        bar
    }
}

/// Centered `ContentUnavailableView`-style placeholder with SF Symbol, title, description, and optional action.
#[derive(IntoElement)]
pub struct EmptyState {
    icon: SfSymbol,
    title: SharedString,
    description: Option<SharedString>,
    action: Option<AnyElement>,
}

impl EmptyState {
    /// Creates an empty state placeholder.
    pub fn new(icon: impl Into<SfSymbol>, title: impl Into<SharedString>) -> Self {
        Self {
            icon: icon.into(),
            title: title.into(),
            description: None,
            action: None,
        }
    }

    /// Sets supporting descriptive text.
    pub fn description(mut self, desc: impl Into<SharedString>) -> Self {
        self.description = Some(desc.into());
        self
    }

    /// Attaches a primary call-to-action element (e.g., a `Button`).
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;

        let mut box_el = div()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.0))
            .w_full()
            .py(px(36.0))
            .px(px(24.0))
            .child(
                Icon::new(self.icon)
                    .point_size(px(38.0))
                    .weight(SymbolWeight::Light)
                    .color(colors.tertiary_label),
            )
            .child(
                div()
                    .text_size(theme.typography.title3)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.label)
                    .child(self.title),
            );

        if let Some(desc) = self.description {
            box_el = box_el.child(
                div()
                    .text_size(theme.typography.body)
                    .text_color(colors.secondary_label)
                    .child(desc),
            );
        }

        if let Some(action) = self.action {
            box_el = box_el.child(div().pt(px(6.0)).child(action));
        }

        box_el
    }
}
