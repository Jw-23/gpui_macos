//! Finder/Mail-style translucent macOS [`Sidebar`], [`SidebarSection`], and [`SidebarItem`].

use gpui::{
    AnimationExt, AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement,
    IntoElement, ParentElement, RenderOnce, SharedString, SpringAnimation,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_symbols::{Icon, SfSymbol, SymbolWeight};
use gpui_macos_theme::ActiveTheme;

type ClickHandler = Box<dyn Fn(&mut Window, &mut App) + 'static>;

/// Default collapsed sidebar width wide enough to center the three macOS traffic lights
/// (`14pt` left + `52pt` lights + `14pt` right = `80pt`) with zero divider or titlebar overlap.
const COLLAPSED_SIDEBAR_WIDTH: f32 = 80.0;

/// Single navigation item inside a [`SidebarSection`].
#[derive(IntoElement)]
pub struct SidebarItem {
    id: ElementId,
    label: SharedString,
    icon: Option<SfSymbol>,
    badge: Option<SharedString>,
    selected: bool,
    indent: u8,
    compact: bool,
    on_click: Option<ClickHandler>,
}

impl SidebarItem {
    /// Creates a sidebar navigation row.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            badge: None,
            selected: false,
            indent: 0,
            compact: false,
            on_click: None,
        }
    }

    /// Sets the leading SF Symbol icon.
    pub fn icon(mut self, symbol: impl Into<SfSymbol>) -> Self {
        self.icon = Some(symbol.into());
        self
    }

    /// Adds a trailing count/status badge label.
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Marks this row as active/selected.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Sets nesting indentation level (`0`, `1`, `2`, ...).
    pub fn indent(mut self, level: u8) -> Self {
        self.indent = level;
        self
    }

    /// Renders only the centered icon (used when sidebar is collapsed).
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Attaches a click handler.
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl SidebarItem {
    fn render_with_compact(
        mut self,
        force_compact: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        if force_compact {
            self.compact = true;
        }
        let theme = cx.theme();
        let colors = theme.colors;
        let is_active = window.is_window_active();

        let (bg, fg, icon_color) = if self.selected {
            if is_active {
                (colors.accent_soft, colors.accent, colors.accent)
            } else {
                (
                    colors.selection_inactive_bg,
                    colors.label,
                    colors.secondary_label,
                )
            }
        } else {
            (gpui::transparent_black(), colors.label, colors.accent)
        };

        let mut row = div()
            .id(self.id)
            .flex()
            .flex_row()
            .items_center()
            .gap(px(8.0))
            .h(if self.compact { px(32.0) } else { px(28.0) })
            .pl(px(10.0 + f32::from(self.indent) * 14.0))
            .pr(px(10.0))
            .rounded(px(7.0))
            .bg(bg)
            .cursor_pointer()
            .when_unselected_hover(self.selected, colors.control_hover);

        if self.compact {
            row = row.justify_center().px(px(0.0));
        }

        if let Some(symbol) = self.icon {
            row = row.child(
                Icon::new(symbol)
                    .point_size(if self.compact { px(16.0) } else { px(14.0) })
                    .weight(if self.selected {
                        SymbolWeight::Semibold
                    } else {
                        SymbolWeight::Regular
                    })
                    .color(icon_color),
            );
        }

        if !self.compact {
            row = row.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(theme.typography.body)
                    .font_weight(if self.selected {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(fg)
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .child(self.label),
            );

            if let Some(badge) = self.badge {
                row = row.child(
                    div()
                        .text_size(px(11.0))
                        .text_color(colors.secondary_label)
                        .child(badge),
                );
            }
        }

        if let Some(handler) = self.on_click {
            row = row.on_click(move |_: &ClickEvent, window, cx| handler(window, cx));
        }

        row
    }
}

impl RenderOnce for SidebarItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.render_with_compact(false, window, cx)
    }
}

trait HoverHelper: StatefulInteractiveElement + Styled {
    fn when_unselected_hover(self, selected: bool, hover_bg: gpui::Hsla) -> Self {
        if selected {
            self
        } else {
            self.hover(move |s| s.bg(hover_bg))
        }
    }
}

impl<T: StatefulInteractiveElement + Styled> HoverHelper for T {}

/// Labeled, optionally collapsible section grouping [`SidebarItem`] rows.
#[derive(IntoElement)]
pub struct SidebarSection {
    title: Option<SharedString>,
    collapsible: bool,
    collapsed: bool,
    on_toggle: Option<ClickHandler>,
    items: Vec<SidebarItem>,
}

impl SidebarSection {
    /// Creates a new sidebar section.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: Some(title.into()),
            collapsible: false,
            collapsed: false,
            on_toggle: None,
            items: Vec::new(),
        }
    }

    /// Makes the section header clickable with a disclosure chevron.
    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    /// Sets whether the section's items are currently hidden.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// Called when the section header is clicked to expand/collapse.
    pub fn on_toggle(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.collapsible = true;
        self.on_toggle = Some(Box::new(handler));
        self
    }

    /// Appends a navigation item.
    pub fn item(mut self, item: SidebarItem) -> Self {
        self.items.push(item);
        self
    }
}

impl SidebarSection {
    fn render_in_rail(
        self,
        rail: bool,
        show_divider: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let colors = cx.theme().colors;

        let mut col = div().flex().flex_col().gap(px(2.0)).w_full();
        if rail {
            if show_divider {
                col = col.child(
                    div()
                        .mx(px(12.0))
                        .my(px(8.0))
                        .h(px(1.0))
                        .bg(colors.separator),
                );
            }
            for item in self.items {
                col = col.child(item.render_with_compact(true, window, cx));
            }
            return col;
        }

        if let Some(title) = self.title {
            let mut header = div()
                .id(ElementId::Name(format!("sb-sec-{}", title).into()))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(10.0))
                .pt(px(10.0))
                .pb(px(3.0))
                .text_size(px(11.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors.secondary_label)
                .whitespace_nowrap()
                .overflow_hidden()
                .child(title);

            if self.collapsible {
                header = header.cursor_pointer().child(
                    Icon::new(if self.collapsed {
                        SfSymbol::ChevronRight
                    } else {
                        SfSymbol::ChevronDown
                    })
                    .point_size(px(9.0))
                    .weight(SymbolWeight::Semibold)
                    .color(colors.tertiary_label),
                );
                if let Some(handler) = self.on_toggle {
                    header = header.on_click(move |_: &ClickEvent, window, cx| {
                        handler(window, cx);
                    });
                }
            }

            col = col.child(header);
        }

        if !self.collapsed {
            for item in self.items {
                col = col.child(item.render_with_compact(false, window, cx));
            }
        }
        col
    }
}

impl RenderOnce for SidebarSection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.render_in_rail(false, false, window, cx)
    }
}

/// Translucent left sidebar panel with macOS traffic-light safe-area spacing.
#[derive(IntoElement)]
pub struct Sidebar {
    id: ElementId,
    width: gpui::Pixels,
    collapsed: bool,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    sections: Vec<SidebarSection>,
}

impl Sidebar {
    /// Creates a sidebar with standard 220pt width.
    pub fn new() -> Self {
        Self {
            id: ElementId::Name("macos-sidebar".into()),
            width: px(220.0),
            collapsed: false,
            header: None,
            footer: None,
            sections: Vec::new(),
        }
    }

    /// Sets a custom element ID for independent collapse spring state.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Sets a custom expanded width.
    pub fn width(mut self, width: impl Into<gpui::Pixels>) -> Self {
        self.width = width.into();
        self
    }

    /// Collapses the sidebar into an 80pt icon rail that cleanly clears the macOS traffic lights.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// Adds a header slot below the traffic lights (e.g., a `SearchField`).
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// Adds a pinned footer slot at the bottom of the sidebar.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Adds a section to the sidebar.
    pub fn section(mut self, section: SidebarSection) -> Self {
        self.sections.push(section);
        self
    }
}

impl Default for Sidebar {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Sidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let spring_cfg = theme.motion.spring_gentle;
        let target_width = if self.collapsed {
            COLLAPSED_SIDEBAR_WIDTH
        } else {
            f32::from(self.width)
        };
        let spring_id = ElementId::Name(format!("{:?}-width-spring", self.id).into());

        let inner_width = if self.collapsed {
            px(COLLAPSED_SIDEBAR_WIDTH)
        } else {
            self.width
        };

        let mut inner = div()
            .flex()
            .flex_col()
            .w(inner_width)
            .h_full()
            .flex_shrink_0()
            .pt(px(44.0)) // Clear native macOS traffic lights comfortably
            .px(if self.collapsed { px(12.0) } else { px(10.0) })
            .pb(px(12.0));

        if let Some(header) = self.header
            && !self.collapsed
        {
            inner = inner.child(div().pb(px(8.0)).child(header));
        }

        let mut scroll_body = div().flex().flex_col().flex_1().min_h_0();
        for (idx, section) in self.sections.into_iter().enumerate() {
            scroll_body =
                scroll_body.child(section.render_in_rail(self.collapsed, idx > 0, window, cx));
        }
        inner = inner.child(scroll_body);

        if let Some(footer) = self.footer {
            inner = inner.child(
                div()
                    .pt(px(8.0))
                    .border_t_1()
                    .border_color(colors.separator)
                    .child(footer),
            );
        }

        div()
            .id(self.id)
            .h_full()
            .bg(colors.sidebar_bg)
            .border_r_1()
            .border_color(colors.separator)
            .overflow_hidden()
            .flex_shrink_0()
            .child(inner)
            .with_spring(
                spring_id,
                SpringAnimation::new(spring_cfg).to(target_width),
                |el, w| el.w(px(w.max(40.0))),
            )
    }
}
