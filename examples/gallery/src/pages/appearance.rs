//! Live Appearance & Liquid Glass theme switcher page.

use gpui::{Context, px};
use gpui_macos::prelude::*;

use crate::state::GalleryApp;

pub fn render(_app: &GalleryApp, cx: &mut Context<GalleryApp>) -> impl IntoElement {
    let theme = cx.theme();
    let is_dark = theme.is_dark;
    let preset_idx = usize::from(matches!(theme.preset, ThemePreset::Sequoia));
    let glass_idx = usize::from(matches!(theme.glass_mode, GlassMode::Tinted));
    let active_accent = theme.accent;

    vstack().gap(px(16.0)).child(
        FormSection::new("macOS Appearance & Liquid Glass")
            .row(
                FormRow::new("Polarity").control(
                    SegmentedControl::new("thm-polarity")
                        .items(["Light", "Dark"])
                        .selected(usize::from(is_dark))
                        .on_change(|idx: &usize, _, cx| {
                            let dark = *idx == 1;
                            MacTheme::update_global(cx, |t| t.set_dark(dark));
                        }),
                ),
            )
            .row(
                FormRow::new("Design Preset")
                    .description("Switch between macOS Tahoe Liquid Glass and classic Sequoia.")
                    .control(
                        SegmentedControl::new("thm-preset")
                            .items(["Tahoe", "Sequoia"])
                            .selected(preset_idx)
                            .on_change(|idx: &usize, _, cx| {
                                let preset = if *idx == 1 {
                                    ThemePreset::Sequoia
                                } else {
                                    ThemePreset::Tahoe
                                };
                                MacTheme::update_global(cx, |t| t.set_preset(preset));
                            }),
                    ),
            )
            .row(
                FormRow::new("Liquid Glass Material").control(
                    SegmentedControl::new("thm-glass")
                        .items(["Clear", "Tinted"])
                        .selected(glass_idx)
                        .on_change(|idx: &usize, _, cx| {
                            let mode = if *idx == 1 {
                                GlassMode::Tinted
                            } else {
                                GlassMode::Clear
                            };
                            MacTheme::update_global(cx, |t| t.set_glass_mode(mode));
                        }),
                ),
            )
            .row(
                FormRow::new("Accent Color").control(
                    ColorPicker::new("thm-accent", active_accent).on_change(
                        |c: &AccentColor, _, cx| {
                            let c = *c;
                            MacTheme::update_global(cx, |t| t.set_accent(c));
                        },
                    ),
                ),
            ),
    )
}
