//! Foundational controls showcase page.

use gpui::{Context, div, px};
use gpui_macos::prelude::*;

use crate::state::GalleryApp;

pub fn render(app: &GalleryApp, cx: &mut Context<GalleryApp>) -> impl IntoElement {
    let e = cx.entity().downgrade();

    vstack()
        .gap(px(18.0))
        .child(Banner::new(
            ToastVariant::Info,
            "All controls automatically adapt to Light/Dark, Tahoe/Sequoia, and active/inactive window chrome.",
        ))
        .child(
            FormSection::new("Buttons & Actions")
                .row(
                    FormRow::new("Variants").control(
                        hstack()
                            .gap(px(8.0))
                            .child(
                                Button::primary("Save")
                                    .icon(SfSymbol::Checkmark)
                                    .shortcut("⌘S"),
                            )
                            .child(Button::secondary("Export").icon(SfSymbol::Share))
                            .child(Button::borderless("Cancel"))
                            .child(Button::destructive("Delete").icon(SfSymbol::Trash))
                            .child(
                                Button::icon_only("tb-star", SfSymbol::StarFill)
                                    .selected(app.toolbar_selected)
                                    .on_click({
                                        let e = e.clone();
                                        move |_, cx| {
                                            let _ = e.update(cx, |this, cx| {
                                                this.toolbar_selected = !this.toolbar_selected;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ),
                    ),
                )
                .row(
                    FormRow::new("Control Sizes")
                        .description("Mini, Small, Regular, and Large macOS metrics.")
                        .control(
                            hstack()
                                .gap(px(8.0))
                                .child(Button::secondary("Mini").mini())
                                .child(Button::secondary("Small").sm())
                                .child(Button::secondary("Regular").regular())
                                .child(Button::primary("Large").lg()),
                        ),
                )
                .row(
                    FormRow::new("Disabled State").control(
                        hstack()
                            .gap(px(8.0))
                            .child(Button::primary("Primary").disabled(true))
                            .child(Button::secondary("Secondary").disabled(true)),
                    ),
                ),
        )
        .child(
            FormSection::new("Selection, Numeric & Indicators")
                .row(
                    FormRow::new("Toggle & Stepper").control(
                        hstack()
                            .gap(px(16.0))
                            .child(
                                Toggle::new("tgl-ctrl", app.notifications).on_change({
                                    let e = e.clone();
                                    move |v: &bool, _, cx| {
                                        let v = *v;
                                        let _ = e.update(cx, |this, cx| {
                                            this.notifications = v;
                                            cx.notify();
                                        });
                                    }
                                }),
                            )
                            .child(
                                Stepper::new("stp-demo", app.stepper_value)
                                    .min(0)
                                    .max(20)
                                    .on_change({
                                        let e = e.clone();
                                        move |v: &i32, _, cx| {
                                            let v = *v;
                                            let _ = e.update(cx, |this, cx| {
                                                this.stepper_value = v;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ),
                    ),
                )
                .row(
                    FormRow::new("Checkboxes & Radios").control(
                        hstack()
                            .gap(px(14.0))
                            .child(
                                Checkbox::new("chk-mixed", app.check_a)
                                    .label("Sync")
                                    .on_change({
                                        let e = e.clone();
                                        move |_, _, cx| {
                                            let _ = e.update(cx, |this, cx| {
                                                this.check_a = match this.check_a {
                                                    CheckboxState::Unchecked => {
                                                        CheckboxState::Checked
                                                    }
                                                    CheckboxState::Checked => {
                                                        CheckboxState::Indeterminate
                                                    }
                                                    CheckboxState::Indeterminate => {
                                                        CheckboxState::Unchecked
                                                    }
                                                };
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .child(
                                RadioButton::new("rad-0", app.radio_idx == 0)
                                    .label("List")
                                    .on_select({
                                        let e = e.clone();
                                        move |_, cx| {
                                            let _ = e.update(cx, |this, cx| {
                                                this.radio_idx = 0;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .child(
                                RadioButton::new("rad-1", app.radio_idx == 1)
                                    .label("Grid")
                                    .on_select({
                                        let e = e.clone();
                                        move |_, cx| {
                                            let _ = e.update(cx, |this, cx| {
                                                this.radio_idx = 1;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ),
                    ),
                )
                .row(
                    FormRow::new("Segmented Control").control(
                        SegmentedControl::new("seg-ctrl")
                            .items(["Overview", "Activity", "Details"])
                            .selected(app.seg_idx)
                            .on_change({
                                let e = e.clone();
                                move |idx: &usize, _, cx| {
                                    let idx = *idx;
                                    let _ = e.update(cx, |this, cx| {
                                        this.seg_idx = idx;
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
                )
                .row(
                    FormRow::new("Slider & Progress").control(
                        hstack()
                            .gap(px(14.0))
                            .child(div().w(px(160.0)).child(
                                Slider::new("sld-ctrl", app.slider_value).on_change(
                                    move |v: &f32, _, cx| {
                                        let v = *v;
                                        let _ = e.update(cx, |this, cx| {
                                            this.slider_value = v;
                                            cx.notify();
                                        });
                                    },
                                ),
                            ))
                            .child(div().w(px(120.0)).child(ProgressBar::new("prg-ctrl", app.slider_value)))
                            .child(Spinner::new()),
                    ),
                )
                .row(
                    FormRow::new("Badges & KeyCaps").control(
                        hstack()
                            .gap(px(6.0))
                            .child(Badge::accent("Active"))
                            .child(Badge::success("Ready"))
                            .child(Badge::warning("Beta"))
                            .child(Badge::destructive("Error"))
                            .child(KeyCap::new("⌘"))
                            .child(KeyCap::new("⇧"))
                            .child(KeyCap::new("P")),
                    ),
                ),
        )
}
