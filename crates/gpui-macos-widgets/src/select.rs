//! Native macOS [`PopUpButton`] (`Select`) and [`ComboBox`] controls.

use std::rc::Rc;

use gpui::{
    Anchor, App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, anchored,
    deferred, div, px,
};
use gpui_macos_symbols::{Icon, SfSymbol, SymbolWeight};
use gpui_macos_theme::ActiveTheme;

type VoidHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
type SelectHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

/// Native macOS pull-down menu trigger (`NSPopUpButton`) with floating checkmark menu.
#[derive(IntoElement)]
pub struct PopUpButton {
    id: ElementId,
    options: Vec<SharedString>,
    selected: usize,
    open: bool,
    on_toggle: Option<VoidHandler>,
    on_select: Option<SelectHandler>,
}

impl PopUpButton {
    /// Creates a new pull-down button.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: Vec::new(),
            selected: 0,
            open: false,
            on_toggle: None,
            on_select: None,
        }
    }

    /// Populates the dropdown items.
    pub fn options<I, S>(mut self, options: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.options = options.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the currently selected index.
    pub fn selected(mut self, index: usize) -> Self {
        self.selected = index;
        self
    }

    /// Controls whether the floating dropdown menu is visible.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Called when the trigger button is clicked.
    pub fn on_toggle(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }

    /// Called with the selected option index.
    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for PopUpButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let current_label = self
            .options
            .get(self.selected)
            .cloned()
            .unwrap_or_else(|| "Select…".into());
        let base_id = self.id;

        let mut trigger = div()
            .id(base_id.clone())
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .min_w(px(150.0))
            .h(px(26.0))
            .px(px(10.0))
            .rounded(px(7.0))
            .bg(colors.control_bg)
            .border_1()
            .border_color(colors.control_border)
            .shadow(theme.shadows.control.clone())
            .cursor_pointer()
            .hover(move |s| s.bg(colors.control_hover))
            .child(
                div()
                    .text_size(theme.typography.body)
                    .text_color(colors.label)
                    .child(current_label),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(16.0))
                    .rounded(px(4.0))
                    .bg(colors.accent)
                    .child(
                        Icon::new(SfSymbol::ChevronUpDown)
                            .point_size(px(9.5))
                            .weight(SymbolWeight::Semibold)
                            .color(colors.accent_text),
                    ),
            );

        if let Some(toggle) = self.on_toggle {
            trigger = trigger.on_click(move |_: &ClickEvent, window, cx| toggle(window, cx));
        }

        let mut root = div().relative().child(trigger);

        if self.open {
            let mut menu = div()
                .flex()
                .flex_col()
                .min_w(px(170.0))
                .p(px(4.0))
                .mt(px(4.0))
                .rounded(theme.radii.popover)
                .bg(colors.popup_bg)
                .border_1()
                .border_color(colors.hairline)
                .shadow(theme.shadows.popover.clone());

            for (idx, opt) in self.options.into_iter().enumerate() {
                let is_sel = idx == self.selected;
                let item_id = ElementId::Name(format!("{:?}-opt-{}", base_id, idx).into());
                let mut row = div()
                    .id(item_id)
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .h(px(24.0))
                    .px(px(8.0))
                    .rounded(px(5.0))
                    .text_size(px(12.5))
                    .cursor_pointer()
                    .text_color(colors.label)
                    .font_weight(if is_sel {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .hover(move |s| s.bg(colors.accent).text_color(colors.accent_text))
                    .child(
                        div()
                            .w(px(14.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(if is_sel {
                                Icon::new(SfSymbol::Checkmark)
                                    .point_size(px(10.0))
                                    .weight(SymbolWeight::Bold)
                                    .color(colors.accent)
                            } else {
                                Icon::new(SfSymbol::Checkmark)
                                    .point_size(px(10.0))
                                    .color(gpui::transparent_black())
                            }),
                    )
                    .child(opt);

                if let Some(on_select) = self.on_select.clone() {
                    row = row.on_click(move |_: &ClickEvent, window, cx| {
                        on_select(&idx, window, cx);
                    });
                }
                menu = menu.child(row);
            }

            root = root.child(deferred(anchored().anchor(Anchor::TopLeft).child(menu)).with_priority(20));
        }

        root
    }
}

/// Editable input paired with a dropdown trigger chevron (`NSComboBox`).
#[derive(IntoElement)]
pub struct ComboBox {
    id: ElementId,
    value: SharedString,
    placeholder: SharedString,
    on_toggle: Option<VoidHandler>,
}

impl ComboBox {
    /// Creates a new combo box.
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: value.into(),
            placeholder: "Choose or type…".into(),
            on_toggle: None,
        }
    }

    /// Sets placeholder text.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Called when the trailing dropdown chevron is clicked.
    pub fn on_toggle(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ComboBox {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        let is_empty = self.value.is_empty();

        let mut btn = div()
            .id(ElementId::Name(format!("{:?}-cb-btn", self.id).into()))
            .flex()
            .items_center()
            .justify_center()
            .w(px(24.0))
            .h_full()
            .border_l_1()
            .border_color(colors.separator)
            .cursor_pointer()
            .hover(move |s| s.bg(colors.control_hover))
            .child(
                Icon::new(SfSymbol::ChevronDown)
                    .point_size(px(9.5))
                    .weight(SymbolWeight::Semibold)
                    .color(colors.secondary_label),
            );

        if let Some(handler) = self.on_toggle {
            btn = btn.on_click(move |_: &ClickEvent, window, cx| handler(window, cx));
        }

        div()
            .id(self.id)
            .flex()
            .flex_row()
            .items_center()
            .min_w(px(170.0))
            .h(px(26.0))
            .rounded(px(7.0))
            .bg(colors.control_bg)
            .border_1()
            .border_color(colors.control_border)
            .overflow_hidden()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px(px(9.0))
                    .text_size(theme.typography.body)
                    .text_color(if is_empty {
                        colors.tertiary_label
                    } else {
                        colors.label
                    })
                    .child(if is_empty {
                        self.placeholder
                    } else {
                        self.value
                    }),
            )
            .child(btn)
    }
}
