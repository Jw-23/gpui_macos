//! Date, Time, Color & native File/Folder pickers showcase page.

use std::path::PathBuf;

use gpui::{Context, div, px};
use gpui_macos::prelude::*;

use crate::state::GalleryApp;

pub fn render(app: &GalleryApp, cx: &mut Context<GalleryApp>) -> impl IntoElement {
    let e = cx.entity().downgrade();
    let accent = cx.theme().accent;

    vstack()
        .gap(px(18.0))
        .child(
            FormSection::new("Date & Time Pickers")
                .row(
                    FormRow::new("Compact Popover DatePicker")
                        .description(format!("Selected: {}", app.selected_date.format_iso()))
                        .control(
                            hstack()
                                .gap(px(10.0))
                                .child(
                                    DatePicker::new("dp-compact", app.selected_date)
                                        .mode(DatePickerMode::Compact)
                                        .open(app.date_popover_open)
                                        .on_toggle({
                                            let e = e.clone();
                                            move |_, cx| {
                                                let _ = e.update(cx, |this, cx| {
                                                    this.date_popover_open =
                                                        !this.date_popover_open;
                                                    cx.notify();
                                                });
                                            }
                                        })
                                        .on_change({
                                            let e = e.clone();
                                            move |d: &MacDate, _, cx| {
                                                let d = *d;
                                                let _ = e.update(cx, |this, cx| {
                                                    this.selected_date = d;
                                                    cx.notify();
                                                });
                                            }
                                        }),
                                )
                                .child(TimePicker::new("tp-demo", app.selected_time).on_change({
                                    let e = e.clone();
                                    move |t: &MacTime, _, cx| {
                                        let t = *t;
                                        let _ = e.update(cx, |this, cx| {
                                            this.selected_time = t;
                                            cx.notify();
                                        });
                                    }
                                })),
                        ),
                )
                .row(
                    FormRow::new("Graphical Calendar").control(
                        DatePicker::new("dp-graph", app.selected_date)
                            .mode(DatePickerMode::Graphical)
                            .on_change({
                                let e = e.clone();
                                move |d: &MacDate, _, cx| {
                                    let d = *d;
                                    let _ = e.update(cx, |this, cx| {
                                        this.selected_date = d;
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
                ),
        )
        .child(
            FormSection::new("Color & Native File Pickers")
                .row(
                    FormRow::new("ColorPicker")
                        .description("Updates the live workspace accent color.")
                        .control(ColorPicker::new("cp-pick", accent).on_change(
                            |c: &AccentColor, _, cx| {
                                let c = *c;
                                MacTheme::update_global(cx, |t| t.set_accent(c));
                            },
                        )),
                )
                .row(
                    FormRow::new("FilePicker (NSOpenPanel)").control(
                        div().w(px(360.0)).child(
                            FilePicker::new("fp-file")
                                .selected_path(app.picked_file.clone())
                                .on_pick({
                                    let e = e.clone();
                                    move |p: &PathBuf, _, cx| {
                                        let p = p.clone();
                                        let _ = e.update(cx, |this, cx| {
                                            this.picked_file = Some(p);
                                            cx.notify();
                                        });
                                    }
                                })
                                .on_clear({
                                    let e = e.clone();
                                    move |_, cx| {
                                        let _ = e.update(cx, |this, cx| {
                                            this.picked_file = None;
                                            cx.notify();
                                        });
                                    }
                                }),
                        ),
                    ),
                )
                .row(
                    FormRow::new("FolderPicker").control(
                        div().w(px(360.0)).child(
                            FilePicker::new("fp-dir")
                                .directories(true)
                                .placeholder("Choose a workspace folder…")
                                .selected_path(app.picked_folder.clone())
                                .on_pick({
                                    let e = e.clone();
                                    move |p: &PathBuf, _, cx| {
                                        let p = p.clone();
                                        let _ = e.update(cx, |this, cx| {
                                            this.picked_folder = Some(p);
                                            cx.notify();
                                        });
                                    }
                                })
                                .on_clear({
                                    move |_, cx| {
                                        let _ = e.update(cx, |this, cx| {
                                            this.picked_folder = None;
                                            cx.notify();
                                        });
                                    }
                                }),
                        ),
                    ),
                ),
        )
}
