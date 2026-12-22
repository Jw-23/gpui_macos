//! Overlays, Popups, Menus & Feedback showcase page.

use gpui::{Context, Window, div, px};
use gpui_macos::prelude::*;

use crate::state::GalleryApp;

struct UtilityPopupView;

impl Render for UtilityPopupView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let colors = theme.colors;
        vstack()
            .size_full()
            .p(px(20.0))
            .pt(px(36.0))
            .gap(px(12.0))
            .bg(colors.window_bg)
            .text_color(colors.label)
            .font_family(theme.typography.font_family.clone())
            .child(
                hstack()
                    .gap(px(10.0))
                    .child(
                        Icon::new(SfSymbol::MacWindow)
                            .point_size(px(20.0))
                            .color(colors.accent),
                    )
                    .child(
                        div()
                            .text_size(theme.typography.title3)
                            .child("Detached Popup Window"),
                    ),
            )
            .child(
                div()
                    .text_size(theme.typography.body)
                    .text_color(colors.secondary_label)
                    .child("Opened via open_popup_window() with native WindowKind::PopUp chrome."),
            )
            .child(spacer())
            .child(Banner::new(
                ToastVariant::Info,
                "This auxiliary window shares live theme updates automatically.",
            ))
    }
}

pub fn render(app: &GalleryApp, cx: &mut Context<GalleryApp>) -> impl IntoElement {
    let e = cx.entity().downgrade();
    let secondary = cx.theme().colors.secondary_label;

    vstack()
        .gap(px(18.0))
        .child(
            FormSection::new("Popups, Modals & Windows")
                .row(
                    FormRow::new("In-Window Popover").control(
                        Popover::new("pop-demo", app.show_popover)
                            .trigger(
                                Button::secondary("Toggle Popover")
                                    .icon(SfSymbol::InfoCircle)
                                    .on_click({
                                        let e = e.clone();
                                        move |_, cx| {
                                            let _ = e.update(cx, |this, cx| {
                                                this.show_popover = !this.show_popover;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .content(
                                vstack()
                                    .gap(px(6.0))
                                    .child(div().text_size(px(13.0)).child("Floating Popover"))
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(secondary)
                                            .child("Anchored via GPUI deferred() + anchored()."),
                                    ),
                            ),
                    ),
                )
                .row(
                    FormRow::new("Detached PopupWindow")
                        .description("Opens a real auxiliary macOS popup window.")
                        .control(
                            Button::primary("Open Popup Window")
                                .icon(SfSymbol::MacWindow)
                                .on_click(|_, cx| {
                                    open_popup_window(
                                        cx,
                                        PopupWindowOptions::default(),
                                        |_, cx| cx.new(|_| UtilityPopupView),
                                    );
                                }),
                        ),
                )
                .row(
                    FormRow::new("Modals & Command Palette").control(
                        hstack()
                            .gap(px(8.0))
                            .child(Button::secondary("Show Sheet").on_click({
                                let e = e.clone();
                                move |_, cx| {
                                    let _ = e.update(cx, |this, cx| {
                                        this.show_sheet = true;
                                        cx.notify();
                                    });
                                }
                            }))
                            .child(Button::destructive("AlertDialog").on_click({
                                let e = e.clone();
                                move |_, cx| {
                                    let _ = e.update(cx, |this, cx| {
                                        this.show_alert = true;
                                        cx.notify();
                                    });
                                }
                            }))
                            .child(
                                Button::secondary("Palette ⌘K")
                                    .icon(SfSymbol::MagnifyingGlass)
                                    .on_click({
                                        let e = e.clone();
                                        move |_, cx| {
                                            let _ = e.update(cx, |this, cx| {
                                                this.show_palette = true;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ),
                    ),
                ),
        )
        .child(
            hstack()
                .gap(px(20.0))
                .items_start()
                .child(
                    Menu::new()
                        .item(
                            MenuItem::new("m-new", "New File")
                                .icon(SfSymbol::Doc)
                                .shortcut("⌘N"),
                        )
                        .item(
                            MenuItem::new("m-copy", "Duplicate")
                                .icon(SfSymbol::Copy)
                                .shortcut("⌘D"),
                        )
                        .separator()
                        .item(MenuItem::new("m-pin", "Pinned").checked(true))
                        .separator()
                        .item(
                            MenuItem::new("m-del", "Move to Trash")
                                .icon(SfSymbol::Trash)
                                .destructive(true)
                                .shortcut("⌘⌫"),
                        ),
                )
                .child(
                    vstack()
                        .gap(px(12.0))
                        .child(
                            Button::secondary("Hover Me for Tooltip")
                                .icon(SfSymbol::QuestionCircle)
                                .tooltip("Hover hint tooltip · ⌘S"),
                        )
                        .child(if app.show_toast {
                            Toast::new("t-demo", "Saved Successfully")
                                .variant(ToastVariant::Success)
                                .message("All changes synced to workspace.")
                                .on_dismiss(move |_, cx| {
                                    let _ = e.update(cx, |this, cx| {
                                        this.show_toast = false;
                                        cx.notify();
                                    });
                                })
                                .into_any_element()
                        } else {
                            div().into_any_element()
                        }),
                ),
        )
}
