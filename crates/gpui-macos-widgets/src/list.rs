//! macOS [`List`], [`ListItem`], and hierarchical [`TreeView`] / [`TreeNode`].

use gpui::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_symbols::{Icon, SfSymbol, SymbolWeight};
use gpui_macos_theme::ActiveTheme;

type ClickHandler = Box<dyn Fn(&mut Window, &mut App) + 'static>;

/// Single selectable row in a [`List`].
pub struct ListItem {
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    icon: Option<SfSymbol>,
    trailing: Option<SharedString>,
    selected: bool,
    on_click: Option<ClickHandler>,
}

impl ListItem {
    /// Creates a new list item.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            icon: None,
            trailing: None,
            selected: false,
            on_click: None,
        }
    }

    /// Sets optional secondary subtitle text.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Sets a leading SF Symbol icon.
    pub fn icon(mut self, icon: impl Into<SfSymbol>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Sets optional trailing metadata text.
    pub fn trailing(mut self, trailing: impl Into<SharedString>) -> Self {
        self.trailing = Some(trailing.into());
        self
    }

    /// Marks the row as selected.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Attaches a click handler.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

/// Clean macOS list container with alternating rows and selection styling.
#[derive(IntoElement)]
pub struct List {
    items: Vec<ListItem>,
    alternating: bool,
}

impl List {
    /// Creates a new list.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            alternating: true,
        }
    }

    /// Enables or disables subtle zebra row backgrounds.
    pub fn alternating(mut self, alternating: bool) -> Self {
        self.alternating = alternating;
        self
    }

    /// Appends a [`ListItem`].
    pub fn item(mut self, item: ListItem) -> Self {
        self.items.push(item);
        self
    }
}

impl Default for List {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for List {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let active = window.is_window_active();

        let mut list = div()
            .flex()
            .flex_col()
            .w_full()
            .rounded(theme.radii.card)
            .bg(colors.group_bg)
            .border_1()
            .border_color(colors.hairline)
            .overflow_hidden()
            .p(px(4.0))
            .gap(px(1.0));

        for (idx, item) in self.items.into_iter().enumerate() {
            let bg = if item.selected {
                if active {
                    colors.accent_soft
                } else {
                    colors.selection_inactive_bg
                }
            } else if self.alternating && idx % 2 == 1 {
                colors.row_alt_bg
            } else {
                gpui::transparent_black()
            };

            let mut text = div().flex().flex_col().flex_1().min_w_0().child(
                div()
                    .text_size(theme.typography.body)
                    .font_weight(if item.selected {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(if item.selected && active {
                        colors.accent
                    } else {
                        colors.label
                    })
                    .child(item.title),
            );

            if let Some(sub) = item.subtitle {
                text = text.child(
                    div()
                        .text_size(px(11.0))
                        .text_color(colors.secondary_label)
                        .child(sub),
                );
            }

            let mut row = div()
                .id(item.id)
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .px(px(10.0))
                .py(px(7.0))
                .rounded(px(6.0))
                .bg(bg)
                .cursor_pointer();

            if let Some(icon) = item.icon {
                row = row.child(
                    Icon::new(icon)
                        .point_size(px(14.0))
                        .color(if item.selected && active {
                            colors.accent
                        } else {
                            colors.secondary_label
                        }),
                );
            }

            row = row.child(text);

            if let Some(tr) = item.trailing {
                row = row.child(
                    div()
                        .text_size(px(11.5))
                        .text_color(colors.secondary_label)
                        .child(tr),
                );
            }

            if let Some(handler) = item.on_click {
                row = row.on_click(move |_: &ClickEvent, window, cx| handler(window, cx));
            }

            list = list.child(row);
        }

        list
    }
}

/// Hierarchical row inside a [`TreeView`].
pub struct TreeNode {
    id: ElementId,
    label: SharedString,
    icon: SfSymbol,
    depth: u8,
    has_children: bool,
    expanded: bool,
    selected: bool,
    on_toggle: Option<ClickHandler>,
}

impl TreeNode {
    /// Creates a new tree node row.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, depth: u8) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: SfSymbol::Doc,
            depth,
            has_children: false,
            expanded: false,
            selected: false,
            on_toggle: None,
        }
    }

    /// Sets the leading SF Symbol icon.
    pub fn icon(mut self, icon: impl Into<SfSymbol>) -> Self {
        self.icon = icon.into();
        self
    }

    /// Marks the node as expandable folder/container with a disclosure triangle.
    pub fn expandable(mut self, expanded: bool) -> Self {
        self.has_children = true;
        self.expanded = expanded;
        self
    }

    /// Marks the node as selected.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Called when the disclosure row is clicked.
    pub fn on_toggle(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(handler));
        self
    }
}

/// Finder / Xcode-style outline [`TreeView`] container.
#[derive(IntoElement)]
pub struct TreeView {
    nodes: Vec<TreeNode>,
}

impl TreeView {
    /// Creates an empty tree view.
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    /// Appends a visible [`TreeNode`].
    pub fn node(mut self, node: TreeNode) -> Self {
        self.nodes.push(node);
        self
    }
}

impl Default for TreeView {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for TreeView {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;

        let mut container = div()
            .flex()
            .flex_col()
            .w_full()
            .p(px(6.0))
            .gap(px(1.0))
            .rounded(theme.radii.card)
            .bg(colors.group_bg)
            .border_1()
            .border_color(colors.hairline);

        for node in self.nodes {
            let mut row = div()
                .id(node.id)
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .h(px(26.0))
                .pl(px(8.0 + f32::from(node.depth) * 16.0))
                .pr(px(10.0))
                .rounded(px(6.0))
                .cursor_pointer()
                .bg(if node.selected {
                    colors.accent_soft
                } else {
                    gpui::transparent_black()
                })
                .hover(move |s| s.bg(colors.control_hover));

            row = row.child(
                div()
                    .w(px(12.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(if node.has_children {
                        Icon::new(if node.expanded {
                            SfSymbol::ChevronDown
                        } else {
                            SfSymbol::ChevronRight
                        })
                        .point_size(px(8.5))
                        .weight(SymbolWeight::Semibold)
                        .color(colors.secondary_label)
                    } else {
                        Icon::new(SfSymbol::ChevronRight)
                            .point_size(px(8.5))
                            .color(gpui::transparent_black())
                    }),
            );

            row = row
                .child(
                    Icon::new(node.icon)
                        .point_size(px(13.0))
                        .color(if node.has_children {
                            colors.accent
                        } else {
                            colors.secondary_label
                        }),
                )
                .child(
                    div()
                        .text_size(theme.typography.body)
                        .text_color(if node.selected {
                            colors.accent
                        } else {
                            colors.label
                        })
                        .child(node.label),
                );

            if let Some(handler) = node.on_toggle {
                row = row.on_click(move |_: &ClickEvent, window, cx| handler(window, cx));
            }

            container = container.child(row);
        }

        container
    }
}
