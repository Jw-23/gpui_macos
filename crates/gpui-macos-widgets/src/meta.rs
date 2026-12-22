//! Metadata primitives: circular [`Avatar`] and keyboard shortcut [`KeyCap`].

use gpui::{
    App, FontWeight, IntoElement, ParentElement, Pixels, RenderOnce, SharedString, Styled, Window,
    div, px,
};
use gpui_macos_theme::ActiveTheme;

/// Circular user avatar badge with initials and optional online status dot.
#[derive(IntoElement)]
pub struct Avatar {
    initials: SharedString,
    size: Pixels,
    online: bool,
}

impl Avatar {
    /// Creates an avatar badge with 1–2 initials.
    pub fn new(initials: impl Into<SharedString>) -> Self {
        Self {
            initials: initials.into(),
            size: px(32.0),
            online: false,
        }
    }

    /// Sets avatar diameter.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = size.into();
        self
    }

    /// Displays a green online status dot.
    pub fn online(mut self, online: bool) -> Self {
        self.online = online;
        self
    }
}

impl RenderOnce for Avatar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let mut root = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .size(self.size)
            .rounded_full()
            .bg(colors.accent_soft)
            .border_1()
            .border_color(colors.hairline)
            .text_size(px(12.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(colors.accent)
            .child(self.initials);

        if self.online {
            root = root.child(
                div()
                    .absolute()
                    .bottom(px(0.0))
                    .right(px(0.0))
                    .size(px(9.0))
                    .rounded_full()
                    .bg(colors.success)
                    .border_1()
                    .border_color(colors.content_bg),
            );
        }

        root
    }
}

/// Crisp keyboard shortcut keycap pill (`⌘`, `⇧`, `K`).
#[derive(IntoElement)]
pub struct KeyCap {
    label: SharedString,
}

impl KeyCap {
    /// Creates a keycap pill.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
        }
    }
}

impl RenderOnce for KeyCap {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        div()
            .flex()
            .items_center()
            .justify_center()
            .min_w(px(22.0))
            .h(px(20.0))
            .px(px(5.0))
            .rounded(px(5.0))
            .bg(colors.control_bg)
            .border_1()
            .border_color(colors.control_border)
            .shadow(theme.shadows.control.clone())
            .text_size(px(11.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(colors.secondary_label)
            .child(self.label)
    }
}
