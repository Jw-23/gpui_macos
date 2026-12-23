//! Spotlight / Raycast-style [`CommandPalette`] quick action launcher.

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_core::Backdrop;
use gpui_macos_symbols::{Icon, SfSymbol};
use gpui_macos_theme::ActiveTheme;

type VoidHandler = Box<dyn Fn(&mut Window, &mut App) + 'static>;

/// Single actionable row in a [`CommandPalette`].
pub struct CommandItem {
    id: ElementId,
    title: SharedString,
    icon: Option<SfSymbol>,
    shortcut: Option<SharedString>,
    on_select: Option<VoidHandler>,
}

impl CommandItem {
    /// Creates a new command item.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            icon: None,
            shortcut: None,
            on_select: None,
        }
    }

    /// Sets a leading SF Symbol icon.
    pub fn icon(mut self, icon: impl Into<SfSymbol>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Sets a trailing keyboard shortcut badge.
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Called when the command is clicked.
    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Box::new(handler));
        self
    }
}

/// Centered Spotlight-style command palette overlay with enter/exit animations.
#[derive(IntoElement)]
pub struct CommandPalette {
    id: ElementId,
    open: bool,
    placeholder: SharedString,
    items: Vec<CommandItem>,
    on_dismiss: Option<VoidHandler>,
}

impl CommandPalette {
    /// Creates a command palette (visible by default; pass [`.open(...)`](Self::open) to animate
    /// both enter and exit).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: true,
            placeholder: "Type a command or search…".into(),
            items: Vec::new(),
            on_dismiss: None,
        }
    }

    /// Controls visibility with enter/exit animation.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Sets search input placeholder text.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Appends a command item.
    pub fn item(mut self, item: CommandItem) -> Self {
        self.items.push(item);
        self
    }

    /// Called when clicking outside the palette.
    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for CommandPalette {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (mounted, opacity, offset_y) =
            crate::dialog::step_modal_presence(&self.id, self.open, window, cx);
        if !mounted {
            return div().into_any_element();
        }

        let theme = cx.theme();
        let colors = theme.colors;

        let mut backdrop = Backdrop::new(ElementId::Name(format!("{:?}-cp-scrim", self.id).into()));
        if let Some(dismiss) = self.on_dismiss {
            backdrop = backdrop.on_click(dismiss);
        }

        let search_bar = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(10.0))
            .px(px(16.0))
            .py(px(12.0))
            .border_b_1()
            .border_color(colors.separator)
            .child(
                Icon::new(SfSymbol::MagnifyingGlass)
                    .point_size(px(16.0))
                    .color(colors.secondary_label),
            )
            .child(
                div()
                    .text_size(px(15.0))
                    .text_color(colors.tertiary_label)
                    .child(self.placeholder),
            );

        let mut list = div().flex().flex_col().p(px(6.0)).gap(px(2.0));
        for item in self.items {
            let mut row = div()
                .id(item.id)
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .h(px(34.0))
                .px(px(10.0))
                .rounded(px(7.0))
                .cursor_pointer()
                .hover(move |s| s.bg(colors.accent_soft))
                .child(
                    Icon::new(item.icon.unwrap_or(SfSymbol::Sparkles))
                        .point_size(px(14.0))
                        .color(colors.accent),
                )
                .child(
                    div()
                        .flex_1()
                        .text_size(theme.typography.body)
                        .text_color(colors.label)
                        .child(item.title),
                );

            if let Some(sc) = item.shortcut {
                row = row.child(
                    div()
                        .px(px(6.0))
                        .py(px(2.0))
                        .rounded(px(4.0))
                        .bg(colors.track_bg)
                        .text_size(px(10.5))
                        .text_color(colors.secondary_label)
                        .child(sc),
                );
            }

            if let Some(on_select) = item.on_select {
                row = row.on_click(move |_: &ClickEvent, window, cx| on_select(window, cx));
            }

            list = list.child(row);
        }

        let panel = div()
            .id(self.id)
            .flex()
            .flex_col()
            .w(px(500.0))
            .mt(px(offset_y))
            .opacity(opacity)
            .rounded(theme.radii.sheet)
            .bg(colors.popup_bg)
            .border_1()
            .border_color(colors.hairline)
            .shadow(theme.shadows.popover.clone())
            .overflow_hidden()
            .child(search_bar)
            .child(list);

        div()
            .absolute()
            .inset_0()
            .flex()
            .items_start()
            .justify_center()
            .pt(px(110.0))
            .child(div().absolute().inset_0().opacity(opacity).child(backdrop))
            .child(panel)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_palette_open_builder() {
        let cp = CommandPalette::new("cp1");
        assert!(cp.open);
        assert!(!cp.open(false).open);
    }
}
