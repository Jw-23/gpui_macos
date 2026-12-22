//! Finder-style [`Breadcrumb`] path navigation bar.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_symbols::{Icon, SfSymbol, SymbolWeight};
use gpui_macos_theme::ActiveTheme;

type BreadcrumbClickHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

/// Single segment inside a [`Breadcrumb`].
pub struct BreadcrumbItem {
    label: SharedString,
    icon: Option<SfSymbol>,
}

impl BreadcrumbItem {
    /// Creates a new breadcrumb segment.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
        }
    }

    /// Attaches a leading SF Symbol icon.
    pub fn icon(mut self, symbol: impl Into<SfSymbol>) -> Self {
        self.icon = Some(symbol.into());
        self
    }
}

/// Horizontal Finder-style path bar separated by SF Symbol chevrons.
#[derive(IntoElement)]
pub struct Breadcrumb {
    id: ElementId,
    items: Vec<BreadcrumbItem>,
    on_select: Option<BreadcrumbClickHandler>,
}

impl Breadcrumb {
    /// Creates a new breadcrumb bar.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            on_select: None,
        }
    }

    /// Appends a segment.
    pub fn item(mut self, item: BreadcrumbItem) -> Self {
        self.items.push(item);
        self
    }

    /// Called with the clicked segment index.
    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Breadcrumb {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let last_idx = self.items.len().saturating_sub(1);
        let base_id = self.id;

        let mut row = div().flex().flex_row().items_center().gap(px(4.0));

        for (idx, item) in self.items.into_iter().enumerate() {
            let is_last = idx == last_idx;
            if idx > 0 {
                row = row.child(
                    Icon::new(SfSymbol::ChevronRight)
                        .point_size(px(9.5))
                        .weight(SymbolWeight::Semibold)
                        .color(colors.tertiary_label),
                );
            }

            let seg_id = ElementId::Name(format!("{:?}-bc-{}", base_id, idx).into());
            let mut seg = div()
                .id(seg_id)
                .flex()
                .flex_row()
                .items_center()
                .gap(px(5.0))
                .px(px(6.0))
                .py(px(3.0))
                .rounded(px(5.0))
                .text_size(px(12.5))
                .text_color(if is_last {
                    colors.label
                } else {
                    colors.secondary_label
                })
                .font_weight(if is_last {
                    FontWeight::MEDIUM
                } else {
                    FontWeight::NORMAL
                });

            if !is_last {
                seg = seg
                    .cursor_pointer()
                    .hover(move |s| s.bg(colors.control_hover).text_color(colors.label));
                if let Some(handler) = self.on_select.clone() {
                    seg = seg.on_click(move |_: &ClickEvent, window, cx| handler(&idx, window, cx));
                }
            }

            if let Some(symbol) = item.icon {
                seg = seg.child(Icon::new(symbol).point_size(px(12.0)).color(if is_last {
                    colors.accent
                } else {
                    colors.secondary_label
                }));
            }

            seg = seg.child(item.label);
            row = row.child(seg);
        }

        row
    }
}
