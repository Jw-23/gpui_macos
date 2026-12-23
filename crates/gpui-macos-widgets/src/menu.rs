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

    /// Returns the number of entries (items and separators) in the menu.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` if the menu has no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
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

/// Right-click context menu wrapper around a trigger element and a [`Menu`].
#[derive(IntoElement)]
pub struct ContextMenu {
    id: ElementId,
    trigger: gpui::AnyElement,
    menu: Menu,
    open: bool,
    on_open_change: Option<Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>>,
}

impl ContextMenu {
    /// Creates a context menu wrapping `trigger` with the provided `menu`.
    pub fn new(id: impl Into<ElementId>, trigger: impl IntoElement, menu: Menu) -> Self {
        Self {
            id: id.into(),
            trigger: trigger.into_any_element(),
            menu,
            open: false,
            on_open_change: None,
        }
    }

    /// Controls whether the context menu is currently visible.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Called when the context menu is requested to open (right-click) or close.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for ContextMenu {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let motion = cx.theme().motion;
        let base_id = self.id;
        let mut root = div().id(base_id.clone()).relative().child(self.trigger);

        if let Some(handler) = self.on_open_change {
            let next = !self.open;
            root = root.on_mouse_down(gpui::MouseButton::Right, move |_, window, cx| {
                handler(&next, window, cx);
            });
        }

        let presence_id = ElementId::Name(format!("{:?}-ctx-presence", base_id).into());
        let animated = gpui_macos_core::AnimatedPresence::new(presence_id, self.open, self.menu)
            .kind(gpui_macos_core::TransitionKind::SlideDown)
            .distance(4.0)
            .enter_duration(motion.duration_fast)
            .exit_duration(motion.duration_fast);

        root = root.child(
            div()
                .absolute()
                .top_full()
                .left_0()
                .mt(px(4.0))
                .child(animated),
        );

        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_tracks_entry_count() {
        let empty = Menu::new();
        assert!(empty.is_empty());
        assert_eq!(empty.len(), 0);

        let menu = Menu::new()
            .item(MenuItem::new("copy", "Copy").shortcut("⌘C"))
            .separator()
            .item(MenuItem::new("delete", "Delete").destructive(true));
        assert!(!menu.is_empty());
        assert_eq!(menu.len(), 3);
    }

    #[test]
    fn context_menu_defaults_closed() {
        let cm = ContextMenu::new("ctx", div(), Menu::new());
        assert!(!cm.open);
        assert!(cm.on_open_change.is_none());

        let opened = cm.open(true);
        assert!(opened.open);
    }
}
