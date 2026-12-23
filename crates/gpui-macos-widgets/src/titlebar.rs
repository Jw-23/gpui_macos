//! Unified macOS titlebar / toolbar header.

use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    Styled, Window, div, px,
};
use gpui_macos_theme::ActiveTheme;

/// Unified macOS window toolbar header with title, optional subtitle, and trailing slot.
#[derive(IntoElement)]
pub struct Titlebar {
    title: SharedString,
    subtitle: Option<SharedString>,
    leading_inset: Pixels,
    trailing: Vec<AnyElement>,
}

impl Titlebar {
    /// Creates a titlebar with the given window/page title.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            leading_inset: px(0.0),
            trailing: Vec::new(),
        }
    }

    /// Adds a subtle secondary subtitle below the title.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Adds extra left padding (e.g., `px(78.0)` when used in a window with no sidebar
    /// so the title clears the native macOS traffic lights).
    pub fn leading_inset(mut self, inset: impl Into<Pixels>) -> Self {
        self.leading_inset = inset.into();
        self
    }

    /// Adds a trailing toolbar item (e.g., an icon button or segmented control).
    pub fn trailing(mut self, item: impl IntoElement) -> Self {
        self.trailing.push(item.into_any_element());
        self
    }
}

impl RenderOnce for Titlebar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;

        let mut heading = div().flex().flex_col().child(
            div()
                .text_size(theme.typography.title3)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors.label)
                .child(self.title),
        );

        if let Some(sub) = self.subtitle {
            heading = heading.child(
                div()
                    .text_size(theme.typography.footnote)
                    .text_color(colors.secondary_label)
                    .child(sub),
            );
        }

        let mut bar = div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .h(px(52.0))
            .pl(px(20.0) + self.leading_inset)
            .pr(px(20.0))
            .bg(colors.toolbar_bg)
            .border_b_1()
            .border_color(colors.separator)
            .flex_shrink_0()
            .child(heading);

        if !self.trailing.is_empty() {
            let mut right = div().flex().flex_row().items_center().gap(px(8.0));
            for item in self.trailing {
                right = right.child(item);
            }
            bar = bar.child(right);
        }

        bar
    }
}
