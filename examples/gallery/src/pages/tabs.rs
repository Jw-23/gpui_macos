//! Tabs & Settings showcase page (`Settings`, `Document`, `Underline`, `Segmented`).

use gpui::{Context, div, px};
use gpui_macos::prelude::*;

use crate::state::GalleryApp;

pub fn render(app: &GalleryApp, cx: &mut Context<GalleryApp>) -> impl IntoElement {
    let colors = cx.theme().colors;
    let card_radius = cx.theme().radii.card;
    let accent = cx.theme().accent;
    let e = cx.entity().downgrade();
    let e_doc = e.clone();
    let e_ul = e.clone();
    let e_pill = e.clone();

    let settings_content = match app.settings_tab {
        0 => FormSection::untitled()
            .row(
                FormRow::new("Auto Save")
                    .description("Save documents automatically while editing.")
                    .control(Toggle::new("st-auto", app.auto_save).on_change({
                        let e = e.clone();
                        move |v: &bool, _, cx| {
                            let v = *v;
                            let _ = e.update(cx, |this, cx| {
                                this.auto_save = v;
                                cx.notify();
                            });
                        }
                    })),
            )
            .row(
                FormRow::new("Startup Page").control(
                    PopUpButton::new("st-startup")
                        .options(["Welcome", "Last Workspace", "Empty Window"])
                        .selected(app.startup_page_idx)
                        .open(app.startup_popup_open)
                        .on_toggle({
                            let e = e.clone();
                            move |_, cx| {
                                let _ = e.update(cx, |this, cx| {
                                    this.startup_popup_open = !this.startup_popup_open;
                                    cx.notify();
                                });
                            }
                        })
                        .on_select({
                            let e = e.clone();
                            move |idx: &usize, _, cx| {
                                let idx = *idx;
                                let _ = e.update(cx, |this, cx| {
                                    this.startup_page_idx = idx;
                                    this.startup_popup_open = false;
                                    cx.notify();
                                });
                            }
                        }),
                ),
            ),
        1 => FormSection::untitled().row(
            FormRow::new("Accent Color").control(
                ColorPicker::new("st-accent", accent).on_change(|c: &AccentColor, _, cx| {
                    let c = *c;
                    MacTheme::update_global(cx, |t| t.set_accent(c));
                }),
            ),
        ),
        2 => FormSection::untitled()
            .row(FormRow::new("Play Sound on Alert").control(Toggle::new("st-sound", true))),
        _ => FormSection::untitled().row(
            FormRow::new("Quick Open").control(
                hstack()
                    .gap(px(4.0))
                    .child(KeyCap::new("⌘"))
                    .child(KeyCap::new("K")),
            ),
        ),
    };

    vstack()
        .gap(px(22.0))
        .child(
            div()
                .rounded(card_radius)
                .border_1()
                .border_color(colors.hairline)
                .bg(colors.group_bg)
                .overflow_hidden()
                .child(
                    TabView::new("settings-tabs")
                        .style(TabStyle::Settings)
                        .selected(app.settings_tab)
                        .tab(TabItem::new("General").icon(SfSymbol::GearFill))
                        .tab(TabItem::new("Appearance").icon(SfSymbol::PaintPaletteFill))
                        .tab(TabItem::new("Notifications").icon(SfSymbol::BellFill))
                        .tab(TabItem::new("Shortcuts").icon(SfSymbol::Keyboard))
                        .on_change(move |idx: &usize, _, cx| {
                            let idx = *idx;
                            let _ = e.update(cx, |this, cx| {
                                this.settings_tab = idx;
                                cx.notify();
                            });
                        })
                        .content(div().p(px(16.0)).child(settings_content)),
                ),
        )
        .child(
            FormSection::new("Document Tabs").row(
                FormRow::new("Editor Strip").control(
                    div().w(px(520.0)).rounded(px(8.0)).overflow_hidden().child(
                        TabView::new("doc-tabs")
                            .style(TabStyle::Document)
                            .selected(app.doc_tab)
                            .tab(
                                TabItem::new("main.rs")
                                    .icon(SfSymbol::CurlyBraces)
                                    .closable(true),
                            )
                            .tab(
                                TabItem::new("Cargo.toml")
                                    .icon(SfSymbol::DocText)
                                    .closable(true),
                            )
                            .tab(
                                TabItem::new("theme.rs")
                                    .icon(SfSymbol::PaintPaletteFill)
                                    .closable(true),
                            )
                            .on_change(move |idx: &usize, _, cx| {
                                let idx = *idx;
                                let _ = e_doc.update(cx, |this, cx| {
                                    this.doc_tab = idx;
                                    cx.notify();
                                });
                            }),
                    ),
                ),
            ),
        )
        .child(
            Card::new()
                .child(
                    TabView::new("underline-tabs")
                        .style(TabStyle::Underline)
                        .selected(app.underline_tab)
                        .tab(TabItem::new("Overview").icon(SfSymbol::House))
                        .tab(TabItem::new("Activity").badge("12"))
                        .tab(TabItem::new("Settings").icon(SfSymbol::Gear))
                        .on_change(move |idx: &usize, _, cx| {
                            let idx = *idx;
                            let _ = e_ul.update(cx, |this, cx| {
                                this.underline_tab = idx;
                                cx.notify();
                            });
                        }),
                )
                .child(div().h(px(16.0)))
                .child(
                    hstack().child(
                        TabView::new("pill-tabs")
                            .style(TabStyle::Segmented)
                            .selected(app.pill_tab)
                            .tab(TabItem::new("Day"))
                            .tab(TabItem::new("Week"))
                            .tab(TabItem::new("Month"))
                            .tab(TabItem::new("Year"))
                            .on_change(move |idx: &usize, _, cx| {
                                let idx = *idx;
                                let _ = e_pill.update(cx, |this, cx| {
                                    this.pill_tab = idx;
                                    cx.notify();
                                });
                            }),
                    ),
                ),
        )
}
