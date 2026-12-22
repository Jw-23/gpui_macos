//! Mail / Finder-style removable [`TokenField`] chips.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use gpui_macos_symbols::{Icon, SfSymbol, SymbolWeight};
use gpui_macos_theme::ActiveTheme;

type RemoveHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

/// Horizontal collection of removable token/tag pills.
#[derive(IntoElement)]
pub struct TokenField {
    id: ElementId,
    tokens: Vec<SharedString>,
    on_remove: Option<RemoveHandler>,
}

impl TokenField {
    /// Creates a token field populated with `tokens`.
    pub fn new<I, S>(id: impl Into<ElementId>, tokens: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        Self {
            id: id.into(),
            tokens: tokens.into_iter().map(Into::into).collect(),
            on_remove: None,
        }
    }

    /// Called with the index when a token's `×` button is clicked.
    pub fn on_remove(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_remove = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for TokenField {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.theme().colors;
        let base_id = self.id;

        let mut container = div()
            .id(base_id.clone())
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(5.0))
            .w_full()
            .min_h(px(30.0))
            .p(px(5.0))
            .rounded(px(7.0))
            .bg(colors.control_bg)
            .border_1()
            .border_color(colors.control_border);

        for (idx, token) in self.tokens.into_iter().enumerate() {
            let mut chip = div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .px(px(8.0))
                .py(px(2.0))
                .rounded_full()
                .bg(colors.accent_soft)
                .text_size(px(12.0))
                .text_color(colors.accent)
                .child(token);

            if let Some(on_remove) = self.on_remove.clone() {
                let rid = ElementId::Name(format!("{:?}-rm-{}", base_id, idx).into());
                chip = chip.child(
                    div()
                        .id(rid)
                        .cursor_pointer()
                        .on_click(move |_: &ClickEvent, window, cx| on_remove(&idx, window, cx))
                        .child(
                            Icon::new(SfSymbol::Xmark)
                                .point_size(px(8.5))
                                .weight(SymbolWeight::Bold)
                                .color(colors.accent),
                        ),
                );
            }

            container = container.child(chip);
        }

        container
    }
}
