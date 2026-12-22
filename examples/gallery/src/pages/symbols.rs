//! Interactive native SF Symbols browser page.

use gpui::{Context, div, px};
use gpui_macos::prelude::*;

use crate::state::GalleryApp;

pub fn render(app: &GalleryApp, cx: &mut Context<GalleryApp>) -> impl IntoElement {
    let theme = cx.theme();
    let colors = theme.colors;
    let control_radius = theme.radii.control;
    let e = cx.entity().downgrade();

    let mode = match app.symbol_mode_idx {
        1 => SymbolRenderingMode::Hierarchical,
        2 => SymbolRenderingMode::Multicolor,
        _ => SymbolRenderingMode::Monochrome,
    };
    let weight = match app.symbol_weight_idx {
        1 => SymbolWeight::Semibold,
        2 => SymbolWeight::Bold,
        _ => SymbolWeight::Regular,
    };

    let mut grid = div().flex().flex_row().flex_wrap().gap(px(10.0)).w_full();
    for symbol in SfSymbol::SHOWCASE {
        let icon_color = if matches!(mode, SymbolRenderingMode::Monochrome) {
            colors.label
        } else {
            colors.accent
        };

        let mut icon = Icon::new(symbol.clone())
            .point_size(px(22.0))
            .weight(weight)
            .rendering_mode(mode)
            .color(icon_color);

        if matches!(symbol, SfSymbol::Wifi | SfSymbol::SpeakerWave3Fill) {
            icon = icon.variable_value(app.symbol_var_value);
        }

        grid = grid.child(
            vstack()
                .items_center()
                .justify_center()
                .gap(px(6.0))
                .w(px(110.0))
                .h(px(74.0))
                .rounded(control_radius)
                .bg(colors.group_bg)
                .border_1()
                .border_color(colors.hairline)
                .child(icon)
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(colors.secondary_label)
                        .child(symbol.name().to_owned()),
                ),
        );
    }

    vstack()
        .gap(px(16.0))
        .child(
            FormSection::new("SF Symbols Configuration")
                .row(
                    FormRow::new("Rendering Mode").control(
                        SegmentedControl::new("sym-mode")
                            .items(["Monochrome", "Hierarchical", "Multicolor"])
                            .selected(app.symbol_mode_idx)
                            .on_change({
                                let e = e.clone();
                                move |idx: &usize, _, cx| {
                                    let idx = *idx;
                                    let _ = e.update(cx, |this, cx| {
                                        this.symbol_mode_idx = idx;
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
                )
                .row(
                    FormRow::new("Weight").control(
                        SegmentedControl::new("sym-weight")
                            .items(["Regular", "Semibold", "Bold"])
                            .selected(app.symbol_weight_idx)
                            .on_change({
                                let e = e.clone();
                                move |idx: &usize, _, cx| {
                                    let idx = *idx;
                                    let _ = e.update(cx, |this, cx| {
                                        this.symbol_weight_idx = idx;
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
                )
                .row(
                    FormRow::new("Variable Value")
                        .description("Applies to dynamic symbols such as wifi & speaker.")
                        .control(div().w(px(200.0)).child(
                            Slider::new("sym-var", app.symbol_var_value).on_change(
                                move |v: &f32, _, cx| {
                                    let v = *v;
                                    let _ = e.update(cx, |this, cx| {
                                        this.symbol_var_value = v;
                                        cx.notify();
                                    });
                                },
                            ),
                        )),
                ),
        )
        .child(grid)
}
