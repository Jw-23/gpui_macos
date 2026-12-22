//! Text & Input controls showcase page.

use gpui::{Context, div, px};
use gpui_macos::prelude::*;

use crate::state::GalleryApp;

pub fn render(app: &GalleryApp, cx: &mut Context<GalleryApp>) -> impl IntoElement {
    let e = cx.entity().downgrade();

    vstack().gap(px(18.0)).child(
        FormSection::new("Text, Search & Selection Inputs")
            .row(
                FormRow::new("TextField")
                    .description("Click and type — supports backspace, arrows, and clear.")
                    .control(
                        div().w(px(300.0)).child(
                            TextField::new("tf-name", app.name_input.clone())
                                .placeholder("Enter your name…")
                                .leading_icon(SfSymbol::PersonCircle),
                        ),
                    ),
            )
            .row(
                FormRow::new("PasswordField")
                    .description("Editable masked field with SF Symbol reveal toggle.")
                    .control(
                        div().w(px(300.0)).child(
                            PasswordField::new(
                                "pf-demo",
                                app.password_input.clone(),
                                app.password_revealed,
                            )
                            .on_toggle_reveal({
                                let e = e.clone();
                                move |_, cx| {
                                    let _ = e.update(cx, |this, cx| {
                                        this.password_revealed = !this.password_revealed;
                                        cx.notify();
                                    });
                                }
                            }),
                        ),
                    ),
            )
            .row(
                FormRow::new("SearchField").control(
                    div().w(px(300.0)).child(
                        SearchField::new("sf-demo", app.search_input.clone())
                            .placeholder("Search workspace…"),
                    ),
                ),
            )
            .row(
                FormRow::new("ComboBox").control(
                    div()
                        .w(px(300.0))
                        .child(ComboBox::new("cb-demo", "SwiftUI Style")),
                ),
            )
            .row(
                FormRow::new("PopUpButton (Select)").control(
                    PopUpButton::new("pop-select")
                        .options(["System Default", "Compact", "Comfortable", "Spacious"])
                        .selected(app.popup_selected)
                        .open(app.popup_open)
                        .on_toggle({
                            let e = e.clone();
                            move |_, cx| {
                                let _ = e.update(cx, |this, cx| {
                                    this.popup_open = !this.popup_open;
                                    cx.notify();
                                });
                            }
                        })
                        .on_select({
                            let e = e.clone();
                            move |idx: &usize, _, cx| {
                                let idx = *idx;
                                let _ = e.update(cx, |this, cx| {
                                    this.popup_selected = idx;
                                    this.popup_open = false;
                                    cx.notify();
                                });
                            }
                        }),
                ),
            )
            .row(
                FormRow::new("TokenField")
                    .description("Click × on any chip to remove it.")
                    .control(
                        div().w(px(320.0)).child(
                            TokenField::new("tok-demo", app.tokens.clone()).on_remove({
                                move |idx: &usize, _, cx| {
                                    let idx = *idx;
                                    let _ = e.update(cx, |this, cx| {
                                        if idx < this.tokens.len() {
                                            this.tokens.remove(idx);
                                        }
                                        cx.notify();
                                    });
                                }
                            }),
                        ),
                    ),
            )
            .row(
                FormRow::new("TextArea").control(
                    div().w(px(340.0)).child(
                        TextArea::new("ta-demo", app.notes_input.clone())
                            .placeholder("Write a note…"),
                    ),
                ),
            ),
    )
}
