//! First-class macOS [`TabView`] supporting `Settings`, `Document`, `Underline`, and `Segmented` styles.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_core::{PageTransition, TransitionKind};
use gpui_macos_symbols::{Icon, SfSymbol, SymbolWeight};
use gpui_macos_theme::ActiveTheme;

type TabChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;
type TabCloseHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;
type TabAddHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// Visual presentation style for [`TabView`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabStyle {
    /// Classic macOS Settings / Preferences icon-above-label tab toolbar.
    #[default]
    Settings,
    /// Safari / Terminal / Finder-style document tab strip with optional close & new-tab buttons.
    Document,
    /// Sleek inline horizontal underline tabs for inspector and detail panes.
    Underline,
    /// Compact pill/track segmented tabs.
    Segmented,
}

/// A single tab entry inside a [`TabView`].
pub struct TabItem {
    label: SharedString,
    icon: Option<SfSymbol>,
    badge: Option<SharedString>,
    closable: bool,
    disabled: bool,
}

impl TabItem {
    /// Creates a new tab item with the given label.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            badge: None,
            closable: false,
            disabled: false,
        }
    }

    /// Sets an SF Symbol icon for the tab.
    pub fn icon(mut self, symbol: impl Into<SfSymbol>) -> Self {
        self.icon = Some(symbol.into());
        self
    }

    /// Adds a subtle trailing count badge.
    pub fn badge(mut self, badge: impl Into<SharedString>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Shows a close button (`xmark`) on document-style tabs.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Disables selecting this tab.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Multi-style macOS tab bar and optional content container.
#[derive(IntoElement)]
pub struct TabView {
    id: ElementId,
    style: TabStyle,
    tabs: Vec<TabItem>,
    selected: usize,
    content: Option<AnyElement>,
    on_change: Option<TabChangeHandler>,
    on_close: Option<TabCloseHandler>,
    on_add: Option<TabAddHandler>,
}

impl TabView {
    /// Creates a new tab view with the given element ID.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            style: TabStyle::Settings,
            tabs: Vec::new(),
            selected: 0,
            content: None,
            on_change: None,
            on_close: None,
            on_add: None,
        }
    }

    /// Sets the visual style of the tab bar.
    pub fn style(mut self, style: TabStyle) -> Self {
        self.style = style;
        self
    }

    /// Appends a [`TabItem`].
    pub fn tab(mut self, item: TabItem) -> Self {
        self.tabs.push(item);
        self
    }

    /// Sets the active tab index.
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }

    /// Attaches the active tab panel content rendered beneath the tab bar.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Called with the newly selected tab index.
    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called with the index when a closable document tab's `×` button is clicked.
    pub fn on_close(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Shows a trailing `+` new-tab button in [`TabStyle::Document`] mode.
    pub fn on_add(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_add = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for TabView {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let base_id = self.id;

        let bar = match self.style {
            TabStyle::Settings => {
                let mut row = div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .gap(px(6.0))
                    .px(px(14.0))
                    .py(px(10.0))
                    .bg(colors.toolbar_bg)
                    .border_b_1()
                    .border_color(colors.separator);

                for (idx, item) in self.tabs.into_iter().enumerate() {
                    let is_selected = idx == self.selected;
                    let on_change = self.on_change.clone();
                    let tab_id = ElementId::Name(format!("{:?}-stab-{}", base_id, idx).into());

                    let fg = if is_selected {
                        colors.accent
                    } else {
                        colors.secondary_label
                    };

                    let mut tab = div()
                        .id(tab_id)
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(4.0))
                        .min_w(px(74.0))
                        .px(px(10.0))
                        .py(px(7.0))
                        .rounded(px(9.0))
                        .text_size(px(11.0))
                        .font_weight(if is_selected {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(fg);

                    if is_selected {
                        tab = tab
                            .bg(colors.tab_active_bg)
                            .border_1()
                            .border_color(colors.hairline)
                            .shadow(theme.shadows.control.clone());
                    } else if !item.disabled {
                        tab = tab
                            .cursor_pointer()
                            .hover(move |s| s.bg(colors.control_hover).text_color(colors.label));
                    }

                    if item.disabled {
                        tab = tab.opacity(0.4);
                    } else if let Some(handler) = on_change {
                        tab = tab
                            .cursor_pointer()
                            .on_click(move |_: &ClickEvent, window, cx| handler(&idx, window, cx));
                    }

                    if let Some(symbol) = item.icon {
                        tab = tab.child(
                            Icon::new(symbol)
                                .point_size(px(19.0))
                                .weight(if is_selected {
                                    SymbolWeight::Semibold
                                } else {
                                    SymbolWeight::Regular
                                })
                                .color(fg),
                        );
                    }

                    tab = tab.child(item.label);
                    row = row.child(tab);
                }

                row
            }
            TabStyle::Document => {
                let mut row = div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .h(px(34.0))
                    .px(px(8.0))
                    .bg(colors.sidebar_bg)
                    .border_b_1()
                    .border_color(colors.separator);

                for (idx, item) in self.tabs.into_iter().enumerate() {
                    let is_selected = idx == self.selected;
                    let on_change = self.on_change.clone();
                    let on_close = self.on_close.clone();
                    let tab_id = ElementId::Name(format!("{:?}-dtab-{}", base_id, idx).into());

                    let mut tab = div()
                        .id(tab_id)
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .h(px(26.0))
                        .px(px(10.0))
                        .rounded(px(6.0))
                        .text_size(px(12.0))
                        .font_weight(if is_selected {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if is_selected {
                            colors.label
                        } else {
                            colors.secondary_label
                        });

                    if is_selected {
                        tab = tab
                            .bg(colors.tab_active_bg)
                            .border_1()
                            .border_color(colors.hairline)
                            .shadow(theme.shadows.control.clone());
                    } else if !item.disabled {
                        tab = tab
                            .cursor_pointer()
                            .hover(move |s| s.bg(colors.control_hover));
                    }

                    if !item.disabled
                        && let Some(handler) = on_change
                    {
                        tab = tab
                            .cursor_pointer()
                            .on_click(move |_: &ClickEvent, window, cx| handler(&idx, window, cx));
                    }

                    if let Some(symbol) = item.icon {
                        tab = tab.child(
                            Icon::new(symbol)
                                .point_size(px(12.0))
                                .color(if is_selected {
                                    colors.accent
                                } else {
                                    colors.secondary_label
                                }),
                        );
                    }

                    tab = tab.child(item.label);

                    if item.closable {
                        let close_id = ElementId::Name(format!("{:?}-close-{}", base_id, idx).into());
                        let mut close_btn = div()
                            .id(close_id)
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(16.0))
                            .rounded_full()
                            .cursor_pointer()
                            .hover(move |s| s.bg(colors.track_bg))
                            .child(
                                Icon::new(SfSymbol::Xmark)
                                    .point_size(px(8.5))
                                    .weight(SymbolWeight::Semibold)
                                    .color(colors.secondary_label),
                            );
                        if let Some(close_handler) = on_close {
                            close_btn = close_btn.on_click(move |_: &ClickEvent, window, cx| {
                                cx.stop_propagation();
                                close_handler(&idx, window, cx);
                            });
                        }
                        tab = tab.child(close_btn);
                    }

                    row = row.child(tab);
                }

                if let Some(add_handler) = self.on_add {
                    let add_id = ElementId::Name(format!("{:?}-add", base_id).into());
                    row = row.child(
                        div()
                            .id(add_id)
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(24.0))
                            .rounded(px(6.0))
                            .cursor_pointer()
                            .hover(move |s| s.bg(colors.control_hover))
                            .on_click(move |_: &ClickEvent, window, cx| add_handler(window, cx))
                            .child(
                                Icon::new(SfSymbol::Plus)
                                    .point_size(px(11.5))
                                    .color(colors.secondary_label),
                            ),
                    );
                }

                row
            }
            TabStyle::Underline => {
                let mut row = div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(18.0))
                    .px(px(4.0))
                    .border_b_1()
                    .border_color(colors.separator);

                for (idx, item) in self.tabs.into_iter().enumerate() {
                    let is_selected = idx == self.selected;
                    let on_change = self.on_change.clone();
                    let tab_id = ElementId::Name(format!("{:?}-utab-{}", base_id, idx).into());

                    let fg = if is_selected {
                        colors.label
                    } else {
                        colors.secondary_label
                    };

                    let mut tab = div()
                        .id(tab_id)
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .pb(px(9.0))
                        .pt(px(4.0))
                        .border_b_2()
                        .border_color(if is_selected {
                            colors.accent
                        } else {
                            gpui::transparent_black()
                        })
                        .text_size(theme.typography.body)
                        .font_weight(if is_selected {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(fg);

                    if !item.disabled {
                        tab = tab
                            .cursor_pointer()
                            .hover(move |s| s.text_color(colors.label));
                        if let Some(handler) = on_change {
                            tab = tab.on_click(move |_: &ClickEvent, window, cx| {
                                handler(&idx, window, cx);
                            });
                        }
                    }

                    if let Some(symbol) = item.icon {
                        tab = tab.child(Icon::new(symbol).point_size(px(13.0)).color(if is_selected {
                            colors.accent
                        } else {
                            colors.secondary_label
                        }));
                    }

                    tab = tab.child(item.label);

                    if let Some(badge) = item.badge {
                        tab = tab.child(
                            div()
                                .px(px(6.0))
                                .py(px(1.0))
                                .rounded_full()
                                .bg(colors.track_bg)
                                .text_size(px(10.0))
                                .text_color(colors.secondary_label)
                                .child(badge),
                        );
                    }

                    row = row.child(tab);
                }

                row
            }
            TabStyle::Segmented => {
                let mut row = div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .h(px(28.0))
                    .p(px(2.0))
                    .gap(px(2.0))
                    .rounded(px(8.0))
                    .bg(colors.track_bg);

                for (idx, item) in self.tabs.into_iter().enumerate() {
                    let is_selected = idx == self.selected;
                    let on_change = self.on_change.clone();
                    let tab_id = ElementId::Name(format!("{:?}-ptab-{}", base_id, idx).into());

                    let mut tab = div()
                        .id(tab_id)
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .gap(px(5.0))
                        .h_full()
                        .px(px(12.0))
                        .rounded(px(6.0))
                        .text_size(px(12.5))
                        .cursor_pointer()
                        .text_color(if is_selected {
                            colors.label
                        } else {
                            colors.secondary_label
                        })
                        .font_weight(if is_selected {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        });

                    if is_selected {
                        tab = tab
                            .bg(colors.tab_active_bg)
                            .shadow(theme.shadows.control.clone());
                    }

                    if !item.disabled
                        && let Some(handler) = on_change
                    {
                        tab = tab.on_click(move |_: &ClickEvent, window, cx| {
                            handler(&idx, window, cx);
                        });
                    }

                    if let Some(symbol) = item.icon {
                        tab = tab.child(Icon::new(symbol).point_size(px(12.0)).color(if is_selected {
                            colors.accent
                        } else {
                            colors.secondary_label
                        }));
                    }
                    tab = tab.child(item.label);
                    row = row.child(tab);
                }

                row
            }
        };

        let mut wrapper = div().flex().flex_col().w_full().child(bar);
        if let Some(content) = self.content {
            let page_id =
                ElementId::Name(format!("{:?}-tab-content-{}", base_id, self.selected).into());
            wrapper = wrapper.child(
                PageTransition::new(page_id, content)
                    .kind(TransitionKind::SlideUp)
                    .distance(6.0)
                    .duration(theme.motion.duration_normal),
            );
        }
        wrapper
    }
}
