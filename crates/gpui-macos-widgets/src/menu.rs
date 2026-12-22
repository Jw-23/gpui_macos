//! Native macOS floating [`Menu`], [`MenuItem`], and [`MenuSeparator`].

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_symbols::{Icon, SfSymbol, SymbolWeight};
use gpui_macos_theme::ActiveTheme;

type ClickHandler = Box<dyn Fn(&mut Window, &mut App) + 'static>;

/// Entry inside a [`Menu`].
pub enum MenuEntry {
    /// Interactive menu item.
    Item(MenuItem),
    /// Horizontal hairline separator.
    Separator,
}

/// Horizontal hairline separator inside a [`Menu`].
pub struct MenuSeparator;

/// Interactive item row in a macOS [`Menu`].
pub struct MenuItem {
    id: ElementId,
    label: SharedString,
    icon: Option<SfSymbol>,
    shortcut: Option<SharedString>,
    checked: bool,
    destructive: bool,
    on_click: Option<ClickHandler>,
}

impl MenuItem {
    /// Creates a menu item.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            shortcut: None,
            checked: false,
            destructive: false,
            on_click: None,
        }
    }

    /// Sets a leading SF Symbol icon.
    pub fn icon(mut self, icon: impl Into<SfSymbol>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Sets a trailing keyboard shortcut glyph (e.g., `"⌘C"`).
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Displays a leading checkmark.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Tints the item red for destructive actions.
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    /// Attaches a click handler.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

/// Elevated macOS context/dropdown menu surface.
#[derive(IntoElement)]
pub struct Menu {
    entries: Vec<MenuEntry>,
}

impl Menu {
    /// Creates an empty menu.
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Appends a [`MenuItem`].
    pub fn item(mut self, item: MenuItem) -> Self {
        self.entries.push(MenuEntry::Item(item));
        self
    }

    /// Appends a hairline separator.
    pub fn separator(mut self) -> Self {
        self.entries.push(MenuEntry::Separator);
        self
    }
}

impl Default for Menu {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Menu {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;

        let mut panel = div()
            .flex()
            .flex_col()
            .min_w(px(210.0))
            .p(px(5.0))
            .rounded(theme.radii.popover)
            .bg(colors.popup_bg)
            .border_1()
            .border_color(colors.hairline)
            .shadow(theme.shadows.popover.clone());

        for entry in self.entries {
            match entry {
                MenuEntry::Separator => {
                    panel = panel.child(
                        div()
                            .my(px(4.0))
                            .mx(px(8.0))
                            .h(px(1.0))
                            .bg(colors.separator),
                    );
                }
                MenuEntry::Item(item) => {
                    let fg = if item.destructive {
                        colors.destructive
                    } else {
                        colors.label
                    };

                    let mut row = div()
                        .id(item.id)
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .h(px(24.0))
                        .px(px(8.0))
                        .rounded(px(5.0))
                        .text_size(px(12.5))
                        .text_color(fg)
                        .cursor_pointer()
                        .hover(move |s| s.bg(colors.accent).text_color(colors.accent_text));

                    if item.checked {
                        row = row.child(
                            Icon::new(SfSymbol::Checkmark)
                                .point_size(px(10.0))
                                .weight(SymbolWeight::Bold)
                                .color(colors.accent),
                        );
                    } else if let Some(icon) = item.icon {
                        row = row.child(Icon::new(icon).point_size(px(12.0)).color(fg));
                    }

                    row = row.child(div().flex_1().child(item.label));

                    if let Some(sc) = item.shortcut {
                        row = row.child(
                            div()
                                .text_size(px(11.0))
                                .text_color(colors.secondary_label)
                                .child(sc),
                        );
                    }

                    if let Some(handler) = item.on_click {
                        row = row.on_click(move |_: &ClickEvent, window, cx| handler(window, cx));
                    }

                    panel = panel.child(row);
                }
            }
        }

        panel
    }
}
